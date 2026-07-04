use coderadar_core::{
    Issue, IssueCategory, IssueId, Location, ParsedFile, Position, Range, Severity,
};
use regex::Regex;
use std::sync::OnceLock;

fn magic_number_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"\b[2-9]\d{2,}\b").expect("valid magic number regex"))
}

fn empty_catch_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"(?i)(catch\s*\([^)]*\)\s*\{\s*\}|catch\s*\{\s*\})")
            .expect("valid empty catch regex")
    })
}

const GOD_CLASS_LINES: u32 = 300;

/// Code smell detector for maintainability issues.
pub struct CodeSmellAnalyzer;

impl CodeSmellAnalyzer {
    pub fn analyze(&self, files: &[ParsedFile]) -> Vec<Issue> {
        let mut issues = Vec::new();

        for file in files {
            issues.extend(self.analyze_file(file));
        }

        issues
    }

    fn analyze_file(&self, file: &ParsedFile) -> Vec<Issue> {
        let mut issues = Vec::new();

        for unit in &file.extracted_units {
            if unit.line_count > GOD_CLASS_LINES {
                issues.push(self.make_issue(
                    &format!("God class/function: {}", unit.name),
                    &format!(
                        "'{}' has {} lines (threshold: {GOD_CLASS_LINES})",
                        unit.name, unit.line_count
                    ),
                    &unit.location,
                    "coderadar/code-smell/god-class",
                    Severity::Medium,
                    "Split into smaller, focused units with single responsibilities",
                ));
            }
        }

        if empty_catch_pattern().is_match(&file.content) {
            issues.push(self.make_issue(
                "Empty catch block",
                "Swallowing exceptions hides failures and complicates debugging",
                &file_location(file, 0),
                "coderadar/code-smell/empty-catch",
                Severity::Medium,
                "Log the error, rethrow, or handle the failure explicitly",
            ));
        }

        let lines: Vec<&str> = file.content.lines().collect();
        for (idx, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//")
                || trimmed.starts_with('#')
                || trimmed.contains("const ")
                || trimmed.contains("static ")
            {
                continue;
            }

            if magic_number_pattern().is_match(line) {
                issues.push(self.make_issue(
                    "Magic number",
                    &format!("Unnamed numeric literal: {}", trimmed),
                    &file_location(file, idx as u32),
                    "coderadar/code-smell/magic-number",
                    Severity::Low,
                    "Extract to a named constant with domain meaning",
                ));
            }

            if line.matches("TODO").count() > 2 || line.matches("FIXME").count() > 1 {
                issues.push(self.make_issue(
                    "Excessive TODO/FIXME markers",
                    "Multiple unresolved TODO/FIXME comments indicate technical debt",
                    &file_location(file, idx as u32),
                    "coderadar/code-smell/excessive-todos",
                    Severity::Low,
                    "Track debt in issues; resolve or remove stale TODOs",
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
            category: IssueCategory::CodeSmell,
            severity,
            title: title.to_string(),
            message: message.to_string(),
            location: location.clone(),
            rule_id: rule_id.to_string(),
            confidence: 0.75,
            suggestion: Some(suggestion.to_string()),
            code_example: None,
            related_locations: Vec::new(),
            metadata: serde_json::json!({}),
        }
    }
}

fn file_location(file: &ParsedFile, line: u32) -> Location {
    Location::new(
        &file.path,
        Range::new(Position::new(line, 0), Position::new(line, 1)),
    )
}

impl Default for CodeSmellAnalyzer {
    fn default() -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coderadar_core::Language;

    #[test]
    fn detects_empty_catch() {
        let file = ParsedFile {
            path: "src/main.rs".into(),
            language: Language::Rust,
            content: "try { foo(); } catch (e) {}".into(),
            content_hash: String::new(),
            line_count: 1,
            byte_size: 0,
            symbol_table: Default::default(),
            extracted_units: Vec::new(),
            call_graph: Default::default(),
            dependency_graph: Default::default(),
            parse_errors: Vec::new(),
        };
        let issues = CodeSmellAnalyzer.analyze(&[file]);
        assert!(issues.iter().any(|i| i.rule_id.contains("empty-catch")));
    }
}
