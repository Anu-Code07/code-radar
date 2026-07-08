use crate::issue_helpers::make_issue;
use coderadar_core::{
    Issue, IssueCategory, Language, ParsedFile, Severity,
};

/// Clean Architecture layer violation detector for Flutter and React projects.
pub struct ArchitectureAnalyzer;

impl ArchitectureAnalyzer {
    pub fn analyze(&self, files: &[ParsedFile]) -> Vec<Issue> {
        let mut issues = Vec::new();
        for file in files {
            issues.extend(self.analyze_file(file));
        }
        issues
    }

    fn analyze_file(&self, file: &ParsedFile) -> Vec<Issue> {
        let mut issues = Vec::new();
        let file_lower = file.path.to_lowercase();

        for import in &file.symbol_table.imports {
            let import_lower = import.path.to_lowercase();

            if file_lower.contains("presentation") && import_lower.contains("data") {
                issues.push(make_issue(
                    IssueCategory::Architecture,
                    "Presentation layer imports Data layer",
                    &format!(
                        "Clean Architecture violation in '{}': presentation must not depend on data (import: {})",
                        file.path, import.path
                    ),
                    &import.location,
                    "coderadar/architecture/presentation-imports-data",
                    Severity::High,
                    "Depend on domain use cases or repository interfaces defined in domain",
                ));
            }

            if file_lower.contains("domain") && import_lower.contains("flutter") {
                issues.push(make_issue(
                    IssueCategory::Architecture,
                    "Domain layer imports Flutter",
                    &format!(
                        "Domain must stay framework-agnostic: '{}' imports {}",
                        file.path, import.path
                    ),
                    &import.location,
                    "coderadar/architecture/domain-imports-flutter",
                    Severity::High,
                    "Keep domain pure Dart; move UI dependencies to presentation",
                ));
            }

            if file_lower.contains("domain")
                && (import_lower.contains("presentation") || import_lower.contains("/ui/"))
            {
                issues.push(make_issue(
                    IssueCategory::Architecture,
                    "Domain layer imports Presentation",
                    &format!("Domain must not depend on UI: '{}' imports {}", file.path, import.path),
                    &import.location,
                    "coderadar/architecture/domain-imports-presentation",
                    Severity::High,
                    "Invert dependency: presentation depends on domain, not vice versa",
                ));
            }

            if file_lower.contains("data") && import_lower.contains("presentation") {
                issues.push(make_issue(
                    IssueCategory::Architecture,
                    "Data layer imports Presentation",
                    &format!("Data layer isolated from UI: '{}' imports {}", file.path, import.path),
                    &import.location,
                    "coderadar/architecture/data-imports-presentation",
                    Severity::High,
                    "Move UI-specific code to presentation layer",
                ));
            }

            // React feature-sliced / clean architecture
            if matches!(file.language, Language::TypeScript | Language::JavaScript) {
                if (file_lower.contains("/ui/") || file_lower.contains("/components/"))
                    && (import_lower.contains("/api/")
                        || import_lower.contains("/infrastructure/")
                        || import_lower.contains("/data/"))
                {
                    issues.push(make_issue(
                        IssueCategory::Architecture,
                        "React UI imports infrastructure/data directly",
                        &format!(
                            "UI components should not import data layer: '{}' imports {}",
                            file.path, import.path
                        ),
                        &import.location,
                        "coderadar/architecture/react-ui-imports-data",
                        Severity::High,
                        "Call hooks/services from a feature layer; keep API clients in infrastructure",
                    ));
                }

                if file_lower.contains("/domain/") && import_lower.contains("react") {
                    issues.push(make_issue(
                        IssueCategory::Architecture,
                        "Domain module imports React",
                        &format!(
                            "Domain/business logic must be framework-agnostic: '{}' imports {}",
                            file.path, import.path
                        ),
                        &import.location,
                        "coderadar/architecture/react-domain-imports-react",
                        Severity::Medium,
                        "Extract pure TypeScript domain logic without React imports",
                    ));
                }
            }
        }

        issues
    }
}

impl Default for ArchitectureAnalyzer {
    fn default() -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coderadar_core::symbol::{ImportInfo, SymbolTable};
    use coderadar_core::{Location, Position, Range};

    fn file_with_import(path: &str, import_path: &str) -> ParsedFile {
        ParsedFile {
            path: path.to_string(),
            language: Language::Dart,
            content: String::new(),
            content_hash: String::new(),
            line_count: 0,
            byte_size: 0,
            symbol_table: SymbolTable {
                imports: vec![ImportInfo {
                    path: import_path.to_string(),
                    alias: None,
                    is_export: false,
                    location: Location::new(
                        path,
                        Range::new(Position::new(0, 0), Position::new(0, 10)),
                    ),
                }],
                ..Default::default()
            },
            extracted_units: Vec::new(),
            call_graph: Default::default(),
            dependency_graph: Default::default(),
            parse_errors: Vec::new(),
        }
    }

    #[test]
    fn detects_presentation_importing_data() {
        let file = file_with_import(
            "lib/presentation/pages/home.dart",
            "package:app/data/models/user.dart",
        );
        let issues = ArchitectureAnalyzer.analyze(&[file]);
        assert!(issues
            .iter()
            .any(|i| i.rule_id.contains("presentation-imports-data")));
    }
}
