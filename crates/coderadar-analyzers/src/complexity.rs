use coderadar_core::{
    Issue, IssueCategory, IssueId, Location, ParsedFile, Position, Range, Severity,
};

/// Thresholds for complexity analysis.
#[derive(Debug, Clone)]
pub struct ComplexityThresholds {
    pub max_cyclomatic: u32,
    pub max_cognitive: u32,
    pub max_method_lines: u32,
    pub max_class_lines: u32,
    pub max_file_lines: u32,
    pub max_parameters: u32,
    pub max_nesting_depth: u32,
}

impl Default for ComplexityThresholds {
    fn default() -> Self {
        Self {
            max_cyclomatic: 10,
            max_cognitive: 15,
            max_method_lines: 50,
            max_class_lines: 300,
            max_file_lines: 500,
            max_parameters: 5,
            max_nesting_depth: 4,
        }
    }
}

/// Complexity metrics for a code unit.
#[derive(Debug, Clone)]
pub struct ComplexityMetrics {
    pub cyclomatic: u32,
    pub cognitive: u32,
    pub line_count: u32,
    pub parameter_count: u32,
    pub nesting_depth: u32,
    pub fan_out: u32,
}

/// Complexity analyzer for code quality metrics.
pub struct ComplexityAnalyzer {
    thresholds: ComplexityThresholds,
}

impl ComplexityAnalyzer {
    pub fn new() -> Self {
        Self {
            thresholds: ComplexityThresholds::default(),
        }
    }

    pub fn with_thresholds(thresholds: ComplexityThresholds) -> Self {
        Self { thresholds }
    }

    pub fn analyze(&self, files: &[ParsedFile]) -> Vec<Issue> {
        let mut issues = Vec::new();

        for file in files {
            if file.line_count > self.thresholds.max_file_lines {
                issues.push(self.file_too_long(file));
            }

            for unit in &file.extracted_units {
                let metrics = self.compute_metrics(&unit.source);
                issues.extend(self.check_unit(file, unit, &metrics));
            }
        }

        issues
    }

    fn compute_metrics(&self, source: &str) -> ComplexityMetrics {
        let cyclomatic = self.cyclomatic_complexity(source);
        let cognitive = self.cognitive_complexity(source);
        let line_count = source.lines().count() as u32;
        let parameter_count = self.count_parameters(source);
        let nesting_depth = self.max_nesting_depth(source);
        let fan_out = 0;

        ComplexityMetrics {
            cyclomatic,
            cognitive,
            line_count,
            parameter_count,
            nesting_depth,
            fan_out,
        }
    }

    fn cyclomatic_complexity(&self, source: &str) -> u32 {
        let keywords = [
            "if", "else", "for", "while", "case", "catch", "&&", "||", "?", "match", "when",
        ];
        let mut complexity = 1u32;
        for kw in keywords {
            complexity += source.matches(kw).count() as u32;
        }
        complexity
    }

    fn cognitive_complexity(&self, source: &str) -> u32 {
        let mut complexity = 0u32;
        let mut nesting = 0u32;
        for line in source.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("if ")
                || trimmed.starts_with("if(")
                || trimmed.contains(" if ")
                || trimmed.starts_with("for ")
                || trimmed.starts_with("while ")
                || trimmed.starts_with("match ")
                || trimmed.starts_with("switch ")
            {
                complexity += 1 + nesting;
                nesting += 1;
            }
            if trimmed == "}" || trimmed.ends_with('}') {
                nesting = nesting.saturating_sub(1);
            }
        }
        complexity
    }

    fn count_parameters(&self, source: &str) -> u32 {
        if let Some(start) = source.find('(') {
            if let Some(end) = source[start..].find(')') {
                let params = &source[start + 1..start + end];
                if params.trim().is_empty() {
                    return 0;
                }
                return params.matches(',').count() as u32 + 1;
            }
        }
        0
    }

    fn max_nesting_depth(&self, source: &str) -> u32 {
        let mut max_depth = 0u32;
        let mut current = 0u32;
        for c in source.chars() {
            match c {
                '{' | '(' => {
                    current += 1;
                    max_depth = max_depth.max(current);
                }
                '}' | ')' => {
                    current = current.saturating_sub(1);
                }
                _ => {}
            }
        }
        max_depth
    }

    fn check_unit(
        &self,
        file: &ParsedFile,
        unit: &coderadar_core::ExtractedUnit,
        metrics: &ComplexityMetrics,
    ) -> Vec<Issue> {
        let mut issues = Vec::new();
        let location = unit.location.clone();

        if metrics.cyclomatic > self.thresholds.max_cyclomatic {
            issues.push(self.make_issue(
                &format!("High cyclomatic complexity in {}", unit.name),
                format!(
                    "Cyclomatic complexity is {} (threshold: {})",
                    metrics.cyclomatic, self.thresholds.max_cyclomatic
                ),
                &location,
                "coderadar/complexity/cyclomatic",
                Severity::Medium,
                metrics,
            ));
        }

        if metrics.line_count > self.thresholds.max_method_lines {
            issues.push(self.make_issue(
                &format!("Long method: {}", unit.name),
                format!(
                    "Method has {} lines (threshold: {})",
                    metrics.line_count, self.thresholds.max_method_lines
                ),
                &location,
                "coderadar/complexity/method-length",
                Severity::Low,
                metrics,
            ));
        }

        if metrics.nesting_depth > self.thresholds.max_nesting_depth {
            issues.push(self.make_issue(
                &format!("Deep nesting in {}", unit.name),
                format!(
                    "Nesting depth is {} (threshold: {})",
                    metrics.nesting_depth, self.thresholds.max_nesting_depth
                ),
                &location,
                "coderadar/complexity/nesting-depth",
                Severity::Medium,
                metrics,
            ));
        }

        if metrics.parameter_count > self.thresholds.max_parameters {
            issues.push(self.make_issue(
                &format!("Too many parameters in {}", unit.name),
                format!(
                    "Function has {} parameters (threshold: {})",
                    metrics.parameter_count, self.thresholds.max_parameters
                ),
                &location,
                "coderadar/complexity/parameter-count",
                Severity::Low,
                metrics,
            ));
        }

        let _ = file;
        issues
    }

    fn file_too_long(&self, file: &ParsedFile) -> Issue {
        Issue {
            id: IssueId::new(),
            category: IssueCategory::Complexity,
            severity: Severity::Low,
            title: format!("File too long: {}", file.path),
            message: format!(
                "File has {} lines (threshold: {})",
                file.line_count, self.thresholds.max_file_lines
            ),
            location: Location::new(
                &file.path,
                Range::new(Position::new(0, 0), Position::new(file.line_count, 0)),
            ),
            rule_id: "coderadar/complexity/file-length".to_string(),
            confidence: 1.0,
            suggestion: Some("Consider splitting this file into smaller modules".to_string()),
            code_example: None,
            related_locations: Vec::new(),
            metadata: serde_json::json!({ "line_count": file.line_count }),
        }
    }

    fn make_issue(
        &self,
        title: &str,
        message: impl Into<String>,
        location: &Location,
        rule_id: &str,
        severity: Severity,
        metrics: &ComplexityMetrics,
    ) -> Issue {
        Issue {
            id: IssueId::new(),
            category: IssueCategory::Complexity,
            severity,
            title: title.to_string(),
            message: message.into(),
            location: location.clone(),
            rule_id: rule_id.to_string(),
            confidence: 1.0,
            suggestion: Some("Refactor to reduce complexity".to_string()),
            code_example: None,
            related_locations: Vec::new(),
            metadata: serde_json::json!({
                "cyclomatic": metrics.cyclomatic,
                "cognitive": metrics.cognitive,
                "line_count": metrics.line_count,
                "nesting_depth": metrics.nesting_depth,
            }),
        }
    }
}

impl Default for ComplexityAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}
