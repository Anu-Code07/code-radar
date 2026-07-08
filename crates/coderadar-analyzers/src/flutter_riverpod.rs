use crate::issue_helpers::{file_location, make_issue};
use coderadar_core::{Issue, IssueCategory, Language, ParsedFile, Severity};

/// Riverpod pattern violation detector for Flutter.
pub struct RiverpodAnalyzer;

impl RiverpodAnalyzer {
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

        let uses_riverpod = content.contains("flutter_riverpod")
            || content.contains("hooks_riverpod")
            || content.contains("riverpod_annotation")
            || content.contains("Provider<")
            || content.contains("StateNotifier")
            || content.contains("@riverpod");

        if !uses_riverpod {
            return issues;
        }

        if content.contains("ref.read(") && content.contains("Widget build(BuildContext") {
            issues.push(make_issue(
                IssueCategory::Flutter,
                "ref.read() used in build method",
                "Use ref.watch() in build to rebuild when provider changes; ref.read() skips rebuilds",
                &file_location(&file.path, 0),
                "coderadar/flutter/riverpod/read-in-build",
                Severity::Medium,
                "Replace ref.read with ref.watch for reactive UI updates",
            ));
        }

        if content.contains("setState(") && uses_riverpod {
            issues.push(make_issue(
                IssueCategory::Flutter,
                "Mixing setState with Riverpod",
                "Avoid setState when using Riverpod; let providers manage state",
                &file_location(&file.path, 0),
                "coderadar/flutter/riverpod/setstate-with-riverpod",
                Severity::Medium,
                "Move state to a StateNotifier or Notifier provider",
            ));
        }

        if path_lower.contains("domain") && uses_riverpod {
            issues.push(make_issue(
                IssueCategory::Flutter,
                "Riverpod used in domain layer",
                "Domain layer must not depend on Riverpod or Flutter",
                &file_location(&file.path, 0),
                "coderadar/flutter/riverpod/riverpod-in-domain",
                Severity::High,
                "Keep providers in presentation/di/ or presentation/providers/",
            ));
        }

        if (content.contains("StateNotifier") || content.contains("@riverpod"))
            && (path_lower.contains("widget") || path_lower.contains("/pages/"))
        {
            issues.push(make_issue(
                IssueCategory::Flutter,
                "Riverpod notifier defined in widget file",
                "StateNotifier/Notifier classes belong in presentation/providers/, not widget files",
                &file_location(&file.path, 0),
                "coderadar/flutter/riverpod/notifier-in-widget-file",
                Severity::High,
                "Extract provider to lib/presentation/providers/<feature>/",
            ));
        }

        if content.contains("ProviderScope") && content.contains("build(BuildContext") {
            issues.push(make_issue(
                IssueCategory::Flutter,
                "ProviderScope inside build",
                "Nesting ProviderScope in build recreates provider scope on every rebuild",
                &file_location(&file.path, 0),
                "coderadar/flutter/riverpod/provider-scope-in-build",
                Severity::Medium,
                "Wrap app root with ProviderScope in main.dart only",
            ));
        }

        if path_lower.contains("data")
            && (content.contains("Provider<") || content.contains("@riverpod"))
            && content.contains("dio")
        {
            issues.push(make_issue(
                IssueCategory::Flutter,
                "HTTP client exposed directly in Riverpod provider",
                "Data layer HTTP calls should be behind repository interfaces",
                &file_location(&file.path, 0),
                "coderadar/flutter/riverpod/direct-http-in-provider",
                Severity::Medium,
                "Inject repository via provider; keep Dio in data layer implementation",
            ));
        }

        if content.contains("ref.watch(") && content.contains("initState") {
            issues.push(make_issue(
                IssueCategory::Flutter,
                "ref.watch in initState",
                "ref.watch should not be called in initState; use ref.listen or watch in build",
                &file_location(&file.path, 0),
                "coderadar/flutter/riverpod/watch-in-initstate",
                Severity::High,
                "Use ref.listen in initState or ref.watch inside build/Consumer",
            ));
        }

        issues
    }
}

impl Default for RiverpodAnalyzer {
    fn default() -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_read_in_build() {
        let file = ParsedFile {
            path: "lib/presentation/home_page.dart".into(),
            language: Language::Dart,
            content: "import 'package:flutter_riverpod/flutter_riverpod.dart';\nWidget build(BuildContext c, WidgetRef ref) { ref.read(fooProvider); }"
                .into(),
            content_hash: String::new(),
            line_count: 1,
            byte_size: 0,
            symbol_table: Default::default(),
            extracted_units: Vec::new(),
            call_graph: Default::default(),
            dependency_graph: Default::default(),
            parse_errors: Vec::new(),
        };
        let issues = RiverpodAnalyzer.analyze_file(&file);
        assert!(issues.iter().any(|i| i.rule_id.contains("read-in-build")));
    }
}
