use coderadar_core::{
    Issue, IssueCategory, IssueId, Location, Severity,
};

pub(crate) fn make_issue(
    category: IssueCategory,
    title: &str,
    message: &str,
    location: &Location,
    rule_id: &str,
    severity: Severity,
    suggestion: &str,
) -> Issue {
    Issue {
        id: IssueId::new(),
        category,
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

pub(crate) fn file_location(file_path: &str, line: u32) -> Location {
    Location::new(
        file_path,
        coderadar_core::Range::new(
            coderadar_core::Position::new(line, 0),
            coderadar_core::Position::new(line, 1),
        ),
    )
}
