use crate::flutter_bloc::BlocAnalyzer;
use crate::flutter_riverpod::RiverpodAnalyzer;
use crate::issue_helpers::{file_location, make_issue};
use coderadar_core::{
    Issue, IssueCategory, Language, ParsedFile, Severity, SymbolKind,
};

const MAX_DART_FILE_LINES: u32 = 200;
const MAX_WIDGET_LINES: u32 = 100;

/// Flutter widget and Dart best-practice analyzer.
pub struct FlutterAnalyzer {
    bloc: BlocAnalyzer,
    riverpod: RiverpodAnalyzer,
}

impl FlutterAnalyzer {
    pub fn new() -> Self {
        Self {
            bloc: BlocAnalyzer,
            riverpod: RiverpodAnalyzer,
        }
    }

    pub fn analyze(&self, files: &[ParsedFile]) -> Vec<Issue> {
        let mut issues = Vec::new();
        for file in files {
            if file.language != Language::Dart {
                continue;
            }
            issues.extend(self.analyze_file(file));
            issues.extend(self.bloc.analyze_file(file));
            issues.extend(self.riverpod.analyze_file(file));
        }
        issues
    }

    fn analyze_file(&self, file: &ParsedFile) -> Vec<Issue> {
        let mut issues = Vec::new();

        if file.line_count > MAX_DART_FILE_LINES {
            issues.push(make_issue(
                IssueCategory::Flutter,
                "Large Dart file",
                &format!("File has {} lines (threshold: {MAX_DART_FILE_LINES})", file.line_count),
                &file_location(&file.path, 0),
                "coderadar/flutter/large-file",
                Severity::Medium,
                "Split into smaller widgets or feature modules",
            ));
        }

        for unit in &file.extracted_units {
            if unit.kind == SymbolKind::Widget && unit.line_count > MAX_WIDGET_LINES {
                issues.push(make_issue(
                    IssueCategory::Flutter,
                    &format!("Large widget: {}", unit.name),
                    &format!(
                        "Widget '{}' has {} lines (threshold: {MAX_WIDGET_LINES})",
                        unit.name, unit.line_count
                    ),
                    &unit.location,
                    "coderadar/flutter/large-widget",
                    Severity::Medium,
                    "Extract sub-widgets to keep build methods small",
                ));
            }
        }

        if file.content.contains("setState(") && file.content.contains("await ") {
            issues.push(make_issue(
                IssueCategory::Flutter,
                "Potential BuildContext use after await",
                "setState combined with await may use a disposed BuildContext",
                &file_location(&file.path, 0),
                "coderadar/flutter/context-after-await",
                Severity::High,
                "Check mounted before setState, or use BLoC/Riverpod state management",
            ));
        }

        if file.content.contains("extends StatelessWidget")
            && !file.content.contains("const ")
            && file.content.contains("Widget build(BuildContext")
        {
            issues.push(make_issue(
                IssueCategory::Flutter,
                "StatelessWidget missing const constructor",
                "Prefer const constructors on StatelessWidgets for rebuild performance",
                &file_location(&file.path, 0),
                "coderadar/flutter/missing-const-constructor",
                Severity::Low,
                "Add a const constructor when all fields are final",
            ));
        }

        issues
    }
}

impl Default for FlutterAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_context_after_await() {
        let file = ParsedFile {
            path: "lib/main.dart".into(),
            language: Language::Dart,
            content: "void f() async { await g(); setState(() {}); }".into(),
            content_hash: String::new(),
            line_count: 5,
            byte_size: 0,
            symbol_table: Default::default(),
            extracted_units: Vec::new(),
            call_graph: Default::default(),
            dependency_graph: Default::default(),
            parse_errors: Vec::new(),
        };
        let issues = FlutterAnalyzer::new().analyze(&[file]);
        assert!(issues
            .iter()
            .any(|i| i.rule_id.contains("context-after-await")));
    }
}
