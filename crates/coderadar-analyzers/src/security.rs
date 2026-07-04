use coderadar_core::{
    Issue, IssueCategory, IssueId, Location, ParsedFile, Position, Range, Severity,
};
use regex::Regex;
use std::sync::OnceLock;

fn api_key_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r#"(?i)(api[_-]?key|apikey)\s*[:=]\s*['"]?[a-zA-Z0-9_\-]{16,}['"]?"#)
            .expect("valid api key regex")
    })
}

fn jwt_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"eyJ[a-zA-Z0-9_-]*\.eyJ[a-zA-Z0-9_-]*\.[a-zA-Z0-9_-]*")
            .expect("valid jwt regex")
    })
}

fn password_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r#"(?i)(password|passwd|pwd)\s*[:=]\s*['"][^'"]{4,}['"]"#)
            .expect("valid password regex")
    })
}

fn hardcoded_secret_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r#"(?i)(secret|token|credential)\s*[:=]\s*['"]?[a-zA-Z0-9_\-]{8,}['"]?"#)
            .expect("valid secret regex")
    })
}

fn insecure_http_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r#"http://[^\s'"]+"#).expect("valid http regex"))
}

fn sql_injection_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r#"(?i)(query|execute|rawQuery)\s*\(\s*['"][^'"]*(\+|\{|\$)"#)
            .expect("valid sql injection regex")
    })
}

/// Security analyzer for detecting common vulnerabilities.
pub struct SecurityAnalyzer;

impl SecurityAnalyzer {
    pub fn analyze(&self, files: &[ParsedFile]) -> Vec<Issue> {
        let mut issues = Vec::new();

        for file in files {
            issues.extend(self.analyze_file(file));
        }

        issues
    }

    fn analyze_file(&self, file: &ParsedFile) -> Vec<Issue> {
        let mut issues = Vec::new();
        let lines: Vec<&str> = file.content.lines().collect();

        for (line_idx, line) in lines.iter().enumerate() {
            let location = Location::new(
                &file.path,
                Range::new(
                    Position::new(line_idx as u32, 0),
                    Position::new(line_idx as u32, line.len() as u32),
                ),
            );

            if api_key_pattern().is_match(line) {
                issues.push(self.make_issue(
                    "Hardcoded API key detected",
                    "API keys should not be hardcoded in source code. Use environment variables or a secrets manager.",
                    &location,
                    "coderadar/security/hardcoded-api-key",
                    Severity::Critical,
                ));
            }

            if jwt_pattern().is_match(line) {
                issues.push(self.make_issue(
                    "Hardcoded JWT token detected",
                    "JWT tokens should not be embedded in source code.",
                    &location,
                    "coderadar/security/hardcoded-jwt",
                    Severity::Critical,
                ));
            }

            if password_pattern().is_match(line) {
                issues.push(self.make_issue(
                    "Hardcoded password detected",
                    "Passwords must never be stored in source code.",
                    &location,
                    "coderadar/security/hardcoded-password",
                    Severity::Critical,
                ));
            }

            if hardcoded_secret_pattern().is_match(line) {
                issues.push(self.make_issue(
                    "Hardcoded secret detected",
                    "Secrets and credentials should be loaded from secure configuration.",
                    &location,
                    "coderadar/security/hardcoded-secret",
                    Severity::High,
                ));
            }

            if insecure_http_pattern().is_match(line)
                && !line.contains("localhost")
                && !line.contains("127.0.0.1")
            {
                issues.push(self.make_issue(
                    "Insecure HTTP URL detected",
                    "Use HTTPS for all external communications.",
                    &location,
                    "coderadar/security/insecure-http",
                    Severity::Medium,
                ));
            }

            if sql_injection_pattern().is_match(line) {
                issues.push(self.make_issue(
                    "Potential SQL injection vulnerability",
                    "Use parameterized queries instead of string concatenation for SQL.",
                    &location,
                    "coderadar/security/sql-injection",
                    Severity::High,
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
    ) -> Issue {
        Issue {
            id: IssueId::new(),
            category: IssueCategory::Security,
            severity,
            title: title.to_string(),
            message: message.to_string(),
            location: location.clone(),
            rule_id: rule_id.to_string(),
            confidence: 0.9,
            suggestion: Some(
                "Move sensitive values to environment variables or a secrets manager".to_string(),
            ),
            code_example: None,
            related_locations: Vec::new(),
            metadata: serde_json::Value::Object(Default::default()),
        }
    }
}

impl Default for SecurityAnalyzer {
    fn default() -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coderadar_core::Language;

    fn make_file(content: &str) -> ParsedFile {
        ParsedFile {
            path: "config.dart".to_string(),
            language: Language::Dart,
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
    fn detects_hardcoded_api_key() {
        let analyzer = SecurityAnalyzer;
        let file = make_file(r#"const apiKey = "sk-abcdefghijklmnop1234";"#);
        let issues = analyzer.analyze(&[file]);
        assert!(!issues.is_empty());
        assert_eq!(issues[0].severity, Severity::Critical);
    }

    #[test]
    fn detects_insecure_http() {
        let analyzer = SecurityAnalyzer;
        let file = make_file(r#"final url = "http://api.example.com/data";"#);
        let issues = analyzer.analyze(&[file]);
        assert!(issues.iter().any(|i| i.rule_id.contains("insecure-http")));
    }
}
