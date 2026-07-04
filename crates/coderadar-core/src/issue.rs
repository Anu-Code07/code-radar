use crate::location::Location;
use crate::severity::Severity;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Category of analysis issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IssueCategory {
    Duplicate,
    DeadCode,
    Security,
    Architecture,
    Complexity,
    Performance,
    CodeSmell,
    Naming,
    Syntax,
    Flutter,
    SemanticDuplicate,
    AiReview,
    UnusedImport,
    Other,
}

/// Unique identifier for an issue.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct IssueId(pub String);

impl IssueId {
    pub fn new() -> Self {
        Self(Uuid::new_v4().to_string())
    }

    pub fn from_string(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

impl Default for IssueId {
    fn default() -> Self {
        Self::new()
    }
}

/// A single analysis finding.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Issue {
    pub id: IssueId,
    pub category: IssueCategory,
    pub severity: Severity,
    pub title: String,
    pub message: String,
    pub location: Location,
    pub rule_id: String,
    pub confidence: f32,
    pub suggestion: Option<String>,
    pub code_example: Option<String>,
    pub related_locations: Vec<Location>,
    pub metadata: serde_json::Value,
}

impl Issue {
    pub fn builder() -> IssueBuilder {
        IssueBuilder::default()
    }
}

/// Builder for constructing issues with fluent API.
#[derive(Debug, Default)]
pub struct IssueBuilder {
    category: Option<IssueCategory>,
    severity: Option<Severity>,
    title: Option<String>,
    message: Option<String>,
    location: Option<Location>,
    rule_id: Option<String>,
    confidence: f32,
    suggestion: Option<String>,
    code_example: Option<String>,
    related_locations: Vec<Location>,
    metadata: serde_json::Value,
}

impl IssueBuilder {
    pub fn category(mut self, category: IssueCategory) -> Self {
        self.category = Some(category);
        self
    }

    pub fn severity(mut self, severity: Severity) -> Self {
        self.severity = Some(severity);
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    pub fn location(mut self, location: Location) -> Self {
        self.location = Some(location);
        self
    }

    pub fn rule_id(mut self, rule_id: impl Into<String>) -> Self {
        self.rule_id = Some(rule_id.into());
        self
    }

    pub fn confidence(mut self, confidence: f32) -> Self {
        self.confidence = confidence;
        self
    }

    pub fn suggestion(mut self, suggestion: impl Into<String>) -> Self {
        self.suggestion = Some(suggestion.into());
        self
    }

    pub fn code_example(mut self, example: impl Into<String>) -> Self {
        self.code_example = Some(example.into());
        self
    }

    pub fn related_location(mut self, location: Location) -> Self {
        self.related_locations.push(location);
        self
    }

    pub fn metadata(mut self, metadata: serde_json::Value) -> Self {
        self.metadata = metadata;
        self
    }

    pub fn build(self) -> Issue {
        Issue {
            id: IssueId::new(),
            category: self.category.unwrap_or(IssueCategory::Other),
            severity: self.severity.unwrap_or_default(),
            title: self.title.unwrap_or_else(|| "Issue".to_string()),
            message: self.message.unwrap_or_default(),
            location: self.location.unwrap_or_else(|| {
                Location::new(
                    "unknown",
                    crate::location::Range::new(
                        crate::location::Position::new(0, 0),
                        crate::location::Position::new(0, 0),
                    ),
                )
            }),
            rule_id: self
                .rule_id
                .unwrap_or_else(|| "coderadar/unknown".to_string()),
            confidence: self.confidence,
            suggestion: self.suggestion,
            code_example: self.code_example,
            related_locations: self.related_locations,
            metadata: self.metadata,
        }
    }
}

/// AI-powered code review result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewResult {
    pub blocking_issues: Vec<Issue>,
    pub non_blocking_issues: Vec<Issue>,
    pub suggestions: Vec<Issue>,
    pub summary: String,
    pub confidence: f32,
}

impl Default for ReviewResult {
    fn default() -> Self {
        Self {
            blocking_issues: Vec::new(),
            non_blocking_issues: Vec::new(),
            suggestions: Vec::new(),
            summary: String::new(),
            confidence: 0.0,
        }
    }
}

/// Complete analysis report for a repository or file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisReport {
    pub id: String,
    pub created_at: DateTime<Utc>,
    pub root_path: String,
    pub issues: Vec<Issue>,
    pub files_analyzed: u64,
    pub lines_analyzed: u64,
    pub duration_ms: u64,
    pub metadata: serde_json::Value,
}

impl AnalysisReport {
    pub fn new(root_path: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            created_at: Utc::now(),
            root_path: root_path.into(),
            issues: Vec::new(),
            files_analyzed: 0,
            lines_analyzed: 0,
            duration_ms: 0,
            metadata: serde_json::Value::Object(Default::default()),
        }
    }

    pub fn issue_count_by_severity(&self) -> std::collections::HashMap<String, u64> {
        let mut counts = std::collections::HashMap::new();
        for issue in &self.issues {
            *counts
                .entry(issue.severity.as_str().to_string())
                .or_insert(0) += 1;
        }
        counts
    }
}
