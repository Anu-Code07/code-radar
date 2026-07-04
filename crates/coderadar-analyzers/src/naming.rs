use coderadar_core::{
    Issue, IssueCategory, IssueId, Language, Location, ParsedFile, Severity, SymbolKind,
};

/// Naming convention checker per language.
pub struct NamingAnalyzer;

impl NamingAnalyzer {
    pub fn analyze(&self, files: &[ParsedFile]) -> Vec<Issue> {
        let mut issues = Vec::new();

        for file in files {
            for unit in &file.extracted_units {
                if let Some(issue) = self.check_unit(file, unit) {
                    issues.push(issue);
                }
            }
        }

        issues
    }

    fn check_unit(&self, file: &ParsedFile, unit: &coderadar_core::ExtractedUnit) -> Option<Issue> {
        match file.language {
            Language::Rust => self.check_rust_name(file, unit),
            Language::Dart | Language::Kotlin => self.check_camel_case(file, unit),
            Language::Python | Language::Go => self.check_snake_case(file, unit),
            _ => None,
        }
    }

    fn check_rust_name(
        &self,
        file: &ParsedFile,
        unit: &coderadar_core::ExtractedUnit,
    ) -> Option<Issue> {
        if matches!(unit.kind, SymbolKind::Function | SymbolKind::Method)
            && !is_snake_case(&unit.name)
            && !unit.name.starts_with("test_")
        {
            return Some(self.make_issue(
                &format!("Non-snake_case Rust symbol: {}", unit.name),
                "Rust functions and methods should use snake_case",
                &unit.location,
                "coderadar/naming/rust-snake-case",
                Severity::Low,
            ));
        }

        if matches!(
            unit.kind,
            SymbolKind::Struct | SymbolKind::Class | SymbolKind::Enum
        ) && !is_pascal_case(&unit.name)
        {
            return Some(self.make_issue(
                &format!("Non-PascalCase Rust type: {}", unit.name),
                "Rust types should use PascalCase",
                &unit.location,
                "coderadar/naming/rust-pascal-case",
                Severity::Low,
            ));
        }

        let _ = file;
        None
    }

    fn check_camel_case(
        &self,
        _file: &ParsedFile,
        unit: &coderadar_core::ExtractedUnit,
    ) -> Option<Issue> {
        if matches!(unit.kind, SymbolKind::Function | SymbolKind::Method)
            && !is_camel_case(&unit.name)
            && !unit.name.starts_with('_')
        {
            return Some(self.make_issue(
                &format!("Non-camelCase symbol: {}", unit.name),
                "Dart/Kotlin methods should use lowerCamelCase",
                &unit.location,
                "coderadar/naming/camel-case",
                Severity::Low,
            ));
        }
        None
    }

    fn check_snake_case(
        &self,
        _file: &ParsedFile,
        unit: &coderadar_core::ExtractedUnit,
    ) -> Option<Issue> {
        if matches!(unit.kind, SymbolKind::Function | SymbolKind::Method)
            && !is_snake_case(&unit.name)
        {
            return Some(self.make_issue(
                &format!("Non-snake_case symbol: {}", unit.name),
                "Python/Go functions should use snake_case",
                &unit.location,
                "coderadar/naming/snake-case",
                Severity::Low,
            ));
        }
        None
    }

    fn make_issue(
        &self,
        title: &str,
        message: &str,
        location: &Location,
        rule_id: &str,
        severity: Severity,
    ) -> Issue {
        Issue {
            id: IssueId::new(),
            category: IssueCategory::Naming,
            severity,
            title: title.to_string(),
            message: message.to_string(),
            location: location.clone(),
            rule_id: rule_id.to_string(),
            confidence: 0.9,
            suggestion: Some("Rename to follow language naming conventions".to_string()),
            code_example: None,
            related_locations: Vec::new(),
            metadata: serde_json::json!({}),
        }
    }
}

fn is_snake_case(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn is_camel_case(name: &str) -> bool {
    let Some(first) = name.chars().next() else {
        return false;
    };
    first.is_ascii_lowercase() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn is_pascal_case(name: &str) -> bool {
    let Some(first) = name.chars().next() else {
        return false;
    };
    first.is_ascii_uppercase() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

impl Default for NamingAnalyzer {
    fn default() -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coderadar_core::{Position, Range, Span};

    fn make_unit(name: &str, kind: SymbolKind, lang: Language) -> coderadar_core::ExtractedUnit {
        coderadar_core::ExtractedUnit {
            id: name.into(),
            name: name.into(),
            kind,
            language: lang,
            file_path: "test.rs".into(),
            location: Location::new(
                "test.rs",
                Range::new(Position::new(0, 0), Position::new(1, 0)),
            ),
            span: Span::new(0, 1),
            source: String::new(),
            normalized_source: String::new(),
            structural_hash: String::new(),
            line_count: 1,
        }
    }

    #[test]
    fn flags_camel_case_rust_function() {
        let unit = make_unit("doSomething", SymbolKind::Function, Language::Rust);
        let file = ParsedFile {
            path: "src/lib.rs".into(),
            language: Language::Rust,
            content: String::new(),
            content_hash: String::new(),
            line_count: 0,
            byte_size: 0,
            symbol_table: Default::default(),
            extracted_units: vec![unit],
            call_graph: Default::default(),
            dependency_graph: Default::default(),
            parse_errors: Vec::new(),
        };
        let issues = NamingAnalyzer.analyze(&[file]);
        assert!(issues.iter().any(|i| i.rule_id.contains("rust-snake-case")));
    }
}
