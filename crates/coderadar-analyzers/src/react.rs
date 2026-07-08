use crate::issue_helpers::{file_location, make_issue};
use coderadar_core::{Issue, IssueCategory, Language, ParsedFile, Severity};

const MAX_COMPONENT_LINES: u32 = 200;

/// React / TypeScript frontend analyzer (hooks, components, clean architecture).
pub struct ReactAnalyzer;

impl ReactAnalyzer {
    pub fn analyze(&self, files: &[ParsedFile]) -> Vec<Issue> {
        let mut issues = Vec::new();
        for file in files {
            if !matches!(file.language, Language::TypeScript | Language::JavaScript) {
                continue;
            }
            if !Self::is_react_file(file) {
                continue;
            }
            issues.extend(self.analyze_file(file));
        }
        issues
    }

    fn is_react_file(file: &ParsedFile) -> bool {
        let c = &file.content;
        c.contains("react")
            || c.contains("useState")
            || c.contains("useEffect")
            || c.contains("jsx")
            || file.path.ends_with(".tsx")
            || file.path.ends_with(".jsx")
    }

    fn analyze_file(&self, file: &ParsedFile) -> Vec<Issue> {
        let mut issues = Vec::new();
        let content = &file.content;
        let path_lower = file.path.to_lowercase();

        if file.line_count > MAX_COMPONENT_LINES {
            issues.push(make_issue(
                IssueCategory::React,
                "Large React component file",
                &format!(
                    "Component file has {} lines (threshold: {MAX_COMPONENT_LINES})",
                    file.line_count
                ),
                &file_location(&file.path, 0),
                "coderadar/react/large-component",
                Severity::Medium,
                "Split into smaller components or custom hooks",
            ));
        }

        // Hooks rules of hooks violations (heuristic)
        if (content.contains("if (") || content.contains("if("))
            && (content.contains("useState(") || content.contains("useEffect("))
            && content.lines().any(|l| {
                let t = l.trim();
                t.starts_with("if ") && (t.contains("useState") || t.contains("useEffect"))
            })
        {
            issues.push(make_issue(
                IssueCategory::React,
                "Conditional hook call",
                "Hooks must not be called inside conditions (Rules of Hooks violation)",
                &file_location(&file.path, 0),
                "coderadar/react/hooks/conditional-hook",
                Severity::High,
                "Call hooks unconditionally at the top level of the component",
            ));
        }

        if content.contains(".map(") && content.contains("key={index}") {
            issues.push(make_issue(
                IssueCategory::React,
                "Array index used as React key",
                "Using array index as key causes reconciliation issues on reorder",
                &file_location(&file.path, 0),
                "coderadar/react/index-as-key",
                Severity::Medium,
                "Use stable unique IDs as keys",
            ));
        }

        if content.contains("fetch(") && content.contains("useEffect")
            && !content.contains("react-query")
            && !content.contains("@tanstack/react-query")
        {
            issues.push(make_issue(
                IssueCategory::React,
                "Raw fetch in useEffect",
                "Server state fetched manually in useEffect; prefer React Query or similar",
                &file_location(&file.path, 0),
                "coderadar/react/raw-fetch-in-effect",
                Severity::Low,
                "Use @tanstack/react-query for caching, retries, and loading states",
            ));
        }

        if (path_lower.contains("/components/") || path_lower.contains("/ui/"))
            && (content.contains("axios") || content.contains("fetch("))
        {
            issues.push(make_issue(
                IssueCategory::React,
                "API call in UI component",
                "UI components should not make direct API calls",
                &file_location(&file.path, 0),
                "coderadar/react/clean-arch/api-in-component",
                Severity::High,
                "Move API calls to hooks/services in features/ or infrastructure/",
            ));
        }

        if content.contains("useState(") && content.len() > 500 {
            let state_count = content.matches("useState(").count();
            if state_count > 5 {
                issues.push(make_issue(
                    IssueCategory::React,
                    "Excessive useState calls",
                    &format!("Component has {state_count} useState calls; consider useReducer or state library"),
                    &file_location(&file.path, 0),
                    "coderadar/react/hooks/excessive-use-state",
                    Severity::Medium,
                    "Consolidate related state or use useReducer/Zustand/Redux",
                ));
            }
        }

        if content.contains("eslint-disable") && content.contains("react-hooks/exhaustive-deps") {
            issues.push(make_issue(
                IssueCategory::React,
                "Disabled exhaustive-deps rule",
                "Disabling react-hooks/exhaustive-deps may hide stale closure bugs",
                &file_location(&file.path, 0),
                "coderadar/react/hooks/disabled-exhaustive-deps",
                Severity::Low,
                "Fix dependency array instead of disabling the lint rule",
            ));
        }

        // Redux/Zustand in wrong layer
        if (path_lower.contains("/domain/") || path_lower.contains("/entities/"))
            && (content.contains("useSelector") || content.contains("useStore"))
        {
            issues.push(make_issue(
                IssueCategory::React,
                "Global state hook in domain layer",
                "Domain/entity modules must not use Redux/Zustand hooks",
                &file_location(&file.path, 0),
                "coderadar/react/clean-arch/state-in-domain",
                Severity::High,
                "Keep domain pure; consume state in presentation components only",
            ));
        }

        issues
    }

    /// Hooks-specific analysis (subset focused on Rules of Hooks).
    pub fn analyze_hooks(&self, files: &[ParsedFile]) -> Vec<Issue> {
        self.analyze(files)
            .into_iter()
            .filter(|i| i.rule_id.contains("/hooks/") || i.rule_id.contains("index-as-key"))
            .collect()
    }

    /// Clean architecture analysis for React feature folders.
    pub fn analyze_clean_arch(&self, files: &[ParsedFile]) -> Vec<Issue> {
        let mut issues = Vec::new();
        for file in files {
            if !matches!(file.language, Language::TypeScript | Language::JavaScript) {
                continue;
            }
            let path_lower = file.path.to_lowercase();
            for import in &file.symbol_table.imports {
                let import_lower = import.path.to_lowercase();
                if (path_lower.contains("/features/") && path_lower.contains("/ui/"))
                    && import_lower.contains("../api/")
                {
                    issues.push(make_issue(
                        IssueCategory::React,
                        "Feature UI imports API module directly",
                        &format!("'{}' bypasses service layer via import '{}'", file.path, import.path),
                        &import.location,
                        "coderadar/react/clean-arch/ui-imports-api",
                        Severity::High,
                        "UI should call feature hooks that wrap API services",
                    ));
                }
            }
        }
        issues.extend(
            self.analyze(files)
                .into_iter()
                .filter(|i| i.rule_id.contains("clean-arch"))
                .collect::<Vec<_>>(),
        );
        issues
    }
}

impl Default for ReactAnalyzer {
    fn default() -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_index_as_key() {
        let file = ParsedFile {
            path: "src/App.tsx".into(),
            language: Language::TypeScript,
            content: "items.map((item, index) => <div key={index} />)".into(),
            content_hash: String::new(),
            line_count: 1,
            byte_size: 0,
            symbol_table: Default::default(),
            extracted_units: Vec::new(),
            call_graph: Default::default(),
            dependency_graph: Default::default(),
            parse_errors: Vec::new(),
        };
        let issues = ReactAnalyzer.analyze(&[file]);
        assert!(issues.iter().any(|i| i.rule_id.contains("index-as-key")));
    }
}
