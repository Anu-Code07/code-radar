use coderadar_core::{
    Issue, IssueCategory, IssueId, Language, Location, ParsedFile, Position, Range, Severity,
    SymbolKind,
};

const MAX_DART_FILE_LINES: u32 = 200;
const MAX_WIDGET_LINES: u32 = 100;

/// Flutter-specific analyzer for widgets, BLoC, and Dart best practices.
pub struct FlutterAnalyzer;

impl FlutterAnalyzer {
    pub fn analyze(&self, files: &[ParsedFile]) -> Vec<Issue> {
        let mut issues = Vec::new();

        for file in files {
            if file.language != Language::Dart {
                continue;
            }
            issues.extend(self.analyze_file(file));
        }

        issues
    }

    fn analyze_file(&self, file: &ParsedFile) -> Vec<Issue> {
        let mut issues = Vec::new();
        let file_lower = file.path.to_lowercase();

        if file.line_count > MAX_DART_FILE_LINES {
            issues.push(self.make_issue(
                "Large Dart file",
                &format!(
                    "File has {} lines (threshold: {MAX_DART_FILE_LINES})",
                    file.line_count
                ),
                &file_location(file, 0),
                "coderadar/flutter/large-file",
                Severity::Medium,
                "Split into smaller widgets, mixins, or feature modules",
            ));
        }

        for unit in &file.extracted_units {
            if unit.kind == SymbolKind::Widget && unit.line_count > MAX_WIDGET_LINES {
                issues.push(self.make_issue(
                    &format!("Large widget: {}", unit.name),
                    &format!(
                        "Widget '{}' has {} lines (threshold: {MAX_WIDGET_LINES})",
                        unit.name, unit.line_count
                    ),
                    &unit.location,
                    "coderadar/flutter/large-widget",
                    Severity::Medium,
                    "Extract sub-widgets or use composition to reduce build method size",
                ));
            }

            if matches!(unit.kind, SymbolKind::Bloc | SymbolKind::Cubit)
                && file_lower.contains("presentation")
                && file_lower.contains("widget")
            {
                issues.push(self.make_issue(
                    &format!("BLoC defined in widget file: {}", unit.name),
                    "BLoC/Cubit classes should live in presentation/bloc/, not widget files",
                    &unit.location,
                    "coderadar/flutter/bloc-in-widget-file",
                    Severity::Medium,
                    "Move BLoC to a dedicated bloc/ directory per Clean Architecture",
                ));
            }
        }

        if file.content.contains("setState(") && file.content.contains("await ") {
            issues.push(self.make_issue(
                "Potential BuildContext use after await",
                "setState combined with await may use a disposed BuildContext",
                &file_location(file, 0),
                "coderadar/flutter/context-after-await",
                Severity::High,
                "Check mounted before setState, or use a BLoC/state management pattern",
            ));
        }

        if file.content.contains("emit(") && file.content.contains("build(BuildContext") {
            issues.push(self.make_issue(
                "emit() called inside build method",
                "State mutations via emit() should not occur during widget build",
                &file_location(file, 0),
                "coderadar/flutter/emit-in-build",
                Severity::High,
                "Trigger BLoC events from callbacks, not from build()",
            ));
        }

        if file.content.contains("extends StatelessWidget")
            && !file.content.contains("const ")
            && file.content.contains("Widget build(BuildContext")
        {
            issues.push(self.make_issue(
                "StatelessWidget missing const constructor",
                "Prefer const constructors on StatelessWidgets for rebuild performance",
                &file_location(file, 0),
                "coderadar/flutter/missing-const-constructor",
                Severity::Low,
                "Add a const constructor if all fields are final",
            ));
        }

        if file_lower.contains("domain") && file.content.contains("package:flutter/") {
            issues.push(self.make_issue(
                "Flutter import in domain layer file",
                "Domain layer must not depend on Flutter framework",
                &file_location(file, 0),
                "coderadar/flutter/domain-flutter-import",
                Severity::High,
                "Keep domain pure Dart; move UI code to presentation",
            ));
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
            category: IssueCategory::Flutter,
            severity,
            title: title.to_string(),
            message: message.to_string(),
            location: location.clone(),
            rule_id: rule_id.to_string(),
            confidence: 0.85,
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

impl Default for FlutterAnalyzer {
    fn default() -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coderadar_core::{Span, SymbolKind};

    fn make_dart_file(path: &str, content: &str, lines: u32) -> ParsedFile {
        ParsedFile {
            path: path.to_string(),
            language: Language::Dart,
            content: content.to_string(),
            content_hash: String::new(),
            line_count: lines,
            byte_size: content.len(),
            symbol_table: Default::default(),
            extracted_units: Vec::new(),
            call_graph: Default::default(),
            dependency_graph: Default::default(),
            parse_errors: Vec::new(),
        }
    }

    #[test]
    fn detects_context_after_await() {
        let content = "void foo() async { await bar(); setState(() {}); }";
        let file = make_dart_file("lib/main.dart", content, 10);
        let issues = FlutterAnalyzer.analyze(&[file]);
        assert!(issues
            .iter()
            .any(|i| i.rule_id.contains("context-after-await")));
    }

    #[test]
    fn detects_large_widget() {
        let unit = coderadar_core::ExtractedUnit {
            id: "w".into(),
            name: "BigWidget".into(),
            kind: SymbolKind::Widget,
            language: Language::Dart,
            file_path: "lib/widgets/big.dart".into(),
            location: Location::new(
                "lib/widgets/big.dart",
                Range::new(Position::new(0, 0), Position::new(120, 0)),
            ),
            span: Span::new(0, 100),
            source: String::new(),
            normalized_source: String::new(),
            structural_hash: String::new(),
            line_count: 120,
        };

        let mut file = make_dart_file("lib/widgets/big.dart", "", 50);
        file.extracted_units.push(unit);

        let issues = FlutterAnalyzer.analyze(&[file]);
        assert!(issues.iter().any(|i| i.rule_id.contains("large-widget")));
    }
}
