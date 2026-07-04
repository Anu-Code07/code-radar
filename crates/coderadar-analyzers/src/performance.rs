use coderadar_core::{
    Issue, IssueCategory, IssueId, Location, ParsedFile, Position, Range, Severity,
};
use regex::Regex;
use std::sync::OnceLock;

fn clone_in_loop_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(
            r"(?s)(for\s+[\w:]+\s+in\s+[^{]+\{.*?\.clone\(\)|while\s*\([^)]*\)\s*\{.*?\.clone\(\))",
        )
        .expect("valid clone-in-loop regex")
    })
}

fn sleep_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"(?i)(thread::sleep|std::thread::sleep|sleep\()").expect("valid sleep regex")
    })
}

fn sync_io_in_async_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"(?i)async\s+fn[^{]*\{[^}]*(std::fs::|File::open|read_to_string)")
            .expect("valid sync-io regex")
    })
}

fn unbounded_collect_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"(?i)\.collect::<Vec<_>>\(\)|\.collect\(\)\s*;").expect("valid collect regex")
    })
}

/// Performance anti-pattern detector.
pub struct PerformanceAnalyzer;

impl PerformanceAnalyzer {
    pub fn analyze(&self, files: &[ParsedFile]) -> Vec<Issue> {
        let mut issues = Vec::new();

        for file in files {
            if file.path.contains("test") || file.path.contains("tests/") {
                continue;
            }
            issues.extend(self.analyze_file(file));
        }

        issues
    }

    fn analyze_file(&self, file: &ParsedFile) -> Vec<Issue> {
        let mut issues = Vec::new();
        let content = &file.content;

        if clone_in_loop_pattern().is_match(content) {
            issues.push(self.make_issue(
                "Clone inside loop",
                "Cloning inside a loop may cause unnecessary allocations on hot paths",
                &Location::new(
                    &file.path,
                    Range::new(Position::new(0, 0), Position::new(0, 1)),
                ),
                "coderadar/performance/clone-in-loop",
                Severity::Medium,
                "Clone once before the loop or use references/indices",
            ));
        }

        if sleep_pattern().is_match(content) && !content.contains("#[test]") {
            issues.push(self.make_issue(
                "Blocking sleep in code",
                "Sleep calls block the current thread and harm throughput",
                &Location::new(
                    &file.path,
                    Range::new(Position::new(0, 0), Position::new(0, 1)),
                ),
                "coderadar/performance/blocking-sleep",
                Severity::Medium,
                "Use async timers (tokio::time::sleep) or backoff strategies",
            ));
        }

        if sync_io_in_async_pattern().is_match(content) {
            issues.push(self.make_issue(
                "Synchronous I/O in async function",
                "Blocking file I/O inside async fn can stall the executor",
                &Location::new(
                    &file.path,
                    Range::new(Position::new(0, 0), Position::new(0, 1)),
                ),
                "coderadar/performance/sync-io-in-async",
                Severity::High,
                "Use tokio::fs or spawn_blocking for file operations",
            ));
        }

        let lines: Vec<&str> = content.lines().collect();
        for (idx, line) in lines.iter().enumerate() {
            if unbounded_collect_pattern().is_match(line)
                && line.contains("filter")
                && line.contains("map")
            {
                issues.push(self.make_issue(
                    "Potentially expensive collect chain",
                    "Chained iterator collect may allocate large intermediate vectors",
                    &Location::new(
                        &file.path,
                        Range::new(Position::new(idx as u32, 0), Position::new(idx as u32, 1)),
                    ),
                    "coderadar/performance/iterator-collect",
                    Severity::Low,
                    "Consider lazy evaluation or pre-allocating with capacity",
                ));
            }

            if line.contains("println!")
                && !file.path.contains("test")
                && !file.path.contains("main.rs")
            {
                issues.push(self.make_issue(
                    "println! in non-entry code",
                    "Console logging in library code adds overhead in production",
                    &Location::new(
                        &file.path,
                        Range::new(Position::new(idx as u32, 0), Position::new(idx as u32, 1)),
                    ),
                    "coderadar/performance/debug-print",
                    Severity::Low,
                    "Use the tracing crate with appropriate log levels",
                ));
            }
        }

        issues
    }

    fn make_issue(
        &self,
        title: &str,
        message: &str,
        location: &Location,
        rule_id: &str,
        severity: Severity,
        suggestion: &str,
    ) -> Issue {
        Issue {
            id: IssueId::new(),
            category: IssueCategory::Performance,
            severity,
            title: title.to_string(),
            message: message.to_string(),
            location: location.clone(),
            rule_id: rule_id.to_string(),
            confidence: 0.8,
            suggestion: Some(suggestion.to_string()),
            code_example: None,
            related_locations: Vec::new(),
            metadata: serde_json::json!({}),
        }
    }
}

impl Default for PerformanceAnalyzer {
    fn default() -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coderadar_core::Language;

    fn make_file(path: &str, content: &str) -> ParsedFile {
        ParsedFile {
            path: path.to_string(),
            language: Language::Rust,
            content: content.to_string(),
            content_hash: String::new(),
            line_count: content.lines().count() as u32,
            byte_size: content.len(),
            symbol_table: Default::default(),
            extracted_units: Vec::new(),
            call_graph: Default::default(),
            dependency_graph: Default::default(),
            parse_errors: Vec::new(),
        }
    }

    #[test]
    fn detects_clone_in_loop() {
        let content = "fn bad() { for i in 0..10 { let x = data.clone(); } }";
        let issues = PerformanceAnalyzer.analyze(&[make_file("src/lib.rs", content)]);
        assert!(issues.iter().any(|i| i.rule_id.contains("clone-in-loop")));
    }

    #[test]
    fn detects_blocking_sleep() {
        let content = "fn wait() { std::thread::sleep(Duration::from_secs(1)); }";
        let issues = PerformanceAnalyzer.analyze(&[make_file("src/worker.rs", content)]);
        assert!(issues.iter().any(|i| i.rule_id.contains("blocking-sleep")));
    }
}
