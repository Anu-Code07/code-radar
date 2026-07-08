use crate::issue_helpers::{file_location, make_issue};
use coderadar_core::{Issue, IssueCategory, Language, ParsedFile, Severity, SymbolKind};

/// BLoC / Cubit pattern violation detector for Flutter.
pub struct BlocAnalyzer;

impl BlocAnalyzer {
    pub fn analyze(&self, files: &[ParsedFile]) -> Vec<Issue> {
        files
            .iter()
            .filter(|f| f.language == Language::Dart)
            .flat_map(|f| self.analyze_file(f))
            .collect()
    }

    pub fn analyze_file(&self, file: &ParsedFile) -> Vec<Issue> {
        let mut issues = Vec::new();
        let path_lower = file.path.to_lowercase();
        let content = &file.content;

        let uses_bloc = content.contains("flutter_bloc")
            || content.contains("package:bloc/")
            || content.contains("extends Bloc<")
            || content.contains("extends Cubit<");

        if !uses_bloc {
            return issues;
        }

        for unit in &file.extracted_units {
            if matches!(unit.kind, SymbolKind::Bloc | SymbolKind::Cubit)
                && (path_lower.contains("widget") || path_lower.contains("/pages/"))
            {
                issues.push(make_issue(
                    IssueCategory::Flutter,
                    &format!("BLoC/Cubit in widget file: {}", unit.name),
                    "BLoC classes belong in presentation/bloc/, not widget/page files",
                    &unit.location,
                    "coderadar/flutter/bloc/bloc-in-widget-file",
                    Severity::High,
                    "Move BLoC to lib/presentation/bloc/<feature>/",
                ));
            }
        }

        if content.contains("emit(") && content.contains("Widget build(BuildContext") {
            issues.push(make_issue(
                IssueCategory::Flutter,
                "emit() called inside build method",
                "State mutations via emit() must not happen during widget build",
                &file_location(&file.path, 0),
                "coderadar/flutter/bloc/emit-in-build",
                Severity::High,
                "Dispatch events from callbacks; let BLoC emit new states",
            ));
        }

        if content.contains("context.read<") && content.contains("await ") {
            issues.push(make_issue(
                IssueCategory::Flutter,
                "context.read after await",
                "Reading BLoC/Cubit from context after async gap may use disposed context",
                &file_location(&file.path, 0),
                "coderadar/flutter/bloc/context-read-after-await",
                Severity::High,
                "Capture bloc reference before await or check context.mounted",
            ));
        }

        if path_lower.contains("domain") && uses_bloc {
            issues.push(make_issue(
                IssueCategory::Flutter,
                "BLoC used in domain layer",
                "Domain layer must not depend on BLoC or Flutter state management",
                &file_location(&file.path, 0),
                "coderadar/flutter/bloc/bloc-in-domain",
                Severity::High,
                "Keep domain pure; use BLoC only in presentation layer",
            ));
        }

        if content.contains("BlocProvider")
            && content.contains("build(BuildContext")
            && !path_lower.contains("main.dart")
            && path_lower.contains("/widgets/")
        {
            issues.push(make_issue(
                IssueCategory::Flutter,
                "BlocProvider inside widget build",
                "Creating BlocProvider in build causes BLoC to be recreated on every rebuild",
                &file_location(&file.path, 0),
                "coderadar/flutter/bloc/provider-in-build",
                Severity::Medium,
                "Hoist BlocProvider above the widget tree or use BlocProvider.value",
            ));
        }

        if content.contains("class ") && content.contains("extends Bloc<") && !content.contains("Equatable")
        {
            issues.push(make_issue(
                IssueCategory::Flutter,
                "BLoC events/states may lack Equatable",
                "BLoC Event/State classes should extend Equatable for reliable equality",
                &file_location(&file.path, 0),
                "coderadar/flutter/bloc/missing-equatable",
                Severity::Low,
                "Add Equatable to Event and State classes",
            ));
        }

        if path_lower.contains("data") && content.contains("extends Bloc<") {
            issues.push(make_issue(
                IssueCategory::Flutter,
                "BLoC defined in data layer",
                "BLoC belongs in presentation layer, not data",
                &file_location(&file.path, 0),
                "coderadar/flutter/bloc/bloc-in-data-layer",
                Severity::High,
                "Move BLoC to presentation/bloc/; keep repositories in data/",
            ));
        }

        issues
    }
}

impl Default for BlocAnalyzer {
    fn default() -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_emit_in_build() {
        let file = ParsedFile {
            path: "lib/presentation/bloc/auth_bloc.dart".into(),
            language: Language::Dart,
            content: "import 'package:flutter_bloc/flutter_bloc.dart';\nWidget build(BuildContext c) { emit(State()); }".into(),
            content_hash: String::new(),
            line_count: 1,
            byte_size: 0,
            symbol_table: Default::default(),
            extracted_units: Vec::new(),
            call_graph: Default::default(),
            dependency_graph: Default::default(),
            parse_errors: Vec::new(),
        };
        let issues = BlocAnalyzer.analyze_file(&file);
        assert!(issues.iter().any(|i| i.rule_id.contains("emit-in-build")));
    }
}
