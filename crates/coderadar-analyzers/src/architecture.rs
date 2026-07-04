use coderadar_core::{Issue, IssueCategory, IssueId, Language, Location, ParsedFile, Severity};

/// Clean Architecture layer violation detector.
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
                issues.push(self.make_issue(
                    "Presentation layer imports Data layer",
                    &format!(
                        "Clean Architecture violation: presentation must not depend on data. \
                         Import '{}' in '{}'",
                        import.path, file.path
                    ),
                    &import.location,
                    "coderadar/architecture/presentation-imports-data",
                    Severity::High,
                    "Move data access behind a domain use case or repository interface",
                ));
            }

            if file_lower.contains("domain") && import_lower.contains("flutter") {
                issues.push(self.make_issue(
                    "Domain layer imports Flutter",
                    &format!(
                        "Domain layer must be framework-agnostic. \
                         Import '{}' in '{}'",
                        import.path, file.path
                    ),
                    &import.location,
                    "coderadar/architecture/domain-imports-flutter",
                    Severity::High,
                    "Remove Flutter imports from domain; depend only on pure Dart types",
                ));
            }

            if file_lower.contains("domain") && import_lower.contains("presentation") {
                issues.push(self.make_issue(
                    "Domain layer imports Presentation layer",
                    &format!(
                        "Domain must not depend on presentation. Import '{}' in '{}'",
                        import.path, file.path
                    ),
                    &import.location,
                    "coderadar/architecture/domain-imports-presentation",
                    Severity::High,
                    "Invert the dependency using interfaces defined in domain",
                ));
            }

            if file_lower.contains("data") && import_lower.contains("presentation") {
                issues.push(self.make_issue(
                    "Data layer imports Presentation layer",
                    &format!(
                        "Data layer must not depend on presentation. Import '{}' in '{}'",
                        import.path, file.path
                    ),
                    &import.location,
                    "coderadar/architecture/data-imports-presentation",
                    Severity::High,
                    "Keep data layer isolated from UI concerns",
                ));
            }

            if file.language == Language::Rust
                && file_lower.contains("domain")
                && (import_lower.contains("sqlx") || import_lower.contains("diesel"))
            {
                issues.push(self.make_issue(
                    "Domain layer imports database crate",
                    &format!(
                        "Domain should not depend on infrastructure. Import '{}' in '{}'",
                        import.path, file.path
                    ),
                    &import.location,
                    "coderadar/architecture/domain-imports-infrastructure",
                    Severity::Medium,
                    "Define repository traits in domain; implement them in the data layer",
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
            category: IssueCategory::Architecture,
            severity,
            title: title.to_string(),
            message: message.to_string(),
            location: location.clone(),
            rule_id: rule_id.to_string(),
            confidence: 0.9,
            suggestion: Some(suggestion.to_string()),
            code_example: None,
            related_locations: Vec::new(),
            metadata: serde_json::json!({}),
        }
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
    use coderadar_core::{Position, Range};

    fn make_file(path: &str, imports: Vec<(&str, &str)>) -> ParsedFile {
        let symbol_table = SymbolTable {
            imports: imports
                .into_iter()
                .map(|(path, alias)| ImportInfo {
                    path: path.to_string(),
                    alias: Some(alias.to_string()),
                    is_export: false,
                    location: Location::new(
                        path,
                        Range::new(Position::new(0, 0), Position::new(0, 10)),
                    ),
                })
                .collect(),
            ..Default::default()
        };

        ParsedFile {
            path: path.to_string(),
            language: Language::Dart,
            content: String::new(),
            content_hash: String::new(),
            line_count: 0,
            byte_size: 0,
            symbol_table,
            extracted_units: Vec::new(),
            call_graph: Default::default(),
            dependency_graph: Default::default(),
            parse_errors: Vec::new(),
        }
    }

    #[test]
    fn detects_presentation_importing_data() {
        let file = make_file(
            "lib/presentation/pages/home_page.dart",
            vec![("package:app/data/models/user.dart", "user")],
        );
        let issues = ArchitectureAnalyzer.analyze(&[file]);
        assert!(issues
            .iter()
            .any(|i| i.rule_id.contains("presentation-imports-data")));
    }

    #[test]
    fn detects_domain_importing_flutter() {
        let file = make_file(
            "lib/domain/entities/user.dart",
            vec![("package:flutter/material.dart", "material")],
        );
        let issues = ArchitectureAnalyzer.analyze(&[file]);
        assert!(issues
            .iter()
            .any(|i| i.rule_id.contains("domain-imports-flutter")));
    }
}
