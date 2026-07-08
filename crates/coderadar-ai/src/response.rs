use crate::provider::AiAnalysisResponse;
use coderadar_core::{Issue, IssueCategory, Location, Position, Range, ReviewResult, Severity};
use serde::Deserialize;
use serde_json::Value;

/// Structured response from AI analysis tasks (design system, custom rules, etc.).
#[derive(Debug, Clone, Deserialize)]
pub struct AiTaskResponse {
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub confidence: f32,
    #[serde(default)]
    pub detected_design_system: Option<String>,
    #[serde(default)]
    pub theme_tokens: Vec<String>,
    #[serde(default)]
    pub issues: Vec<AiIssuePayload>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AiIssuePayload {
    pub title: String,
    pub message: String,
    #[serde(default = "default_severity")]
    pub severity: String,
    pub rule_id: String,
    #[serde(default)]
    pub file_path: String,
    #[serde(default)]
    pub line: u32,
    #[serde(default)]
    pub suggestion: Option<String>,
    #[serde(default)]
    pub component_name: Option<String>,
}

fn default_severity() -> String {
    "medium".to_string()
}

pub fn parse_ai_task_response(response: &str) -> AiTaskResponse {
    if let Ok(parsed) = serde_json::from_str::<AiTaskResponse>(response) {
        return parsed;
    }

    if let Some(json_str) = extract_json_object(response) {
        if let Ok(parsed) = serde_json::from_str::<AiTaskResponse>(json_str) {
            return parsed;
        }
    }

    AiTaskResponse {
        summary: response.to_string(),
        confidence: 0.5,
        detected_design_system: None,
        theme_tokens: Vec::new(),
        issues: Vec::new(),
    }
}

pub fn parse_ai_response(response: &str) -> AiAnalysisResponse {
    if let Ok(parsed) = serde_json::from_str::<AiAnalysisResponse>(response) {
        return parsed;
    }

    if let Some(json_str) = extract_json_object(response) {
        if let Ok(parsed) = serde_json::from_str::<AiAnalysisResponse>(json_str) {
            return parsed;
        }
    }

    AiAnalysisResponse {
        issues: Vec::new(),
        summary: response.to_string(),
        confidence: 0.5,
        refactoring_suggestion: None,
    }
}

pub fn parse_review_response(response: &str) -> ReviewResult {
    if let Ok(parsed) = serde_json::from_str::<ReviewResult>(response) {
        return parsed;
    }

    if let Some(json_str) = extract_json_object(response) {
        if let Ok(parsed) = serde_json::from_str::<ReviewResult>(json_str) {
            return parsed;
        }
    }

    ReviewResult {
        summary: response.to_string(),
        confidence: 0.5,
        ..Default::default()
    }
}

pub fn ai_payloads_to_issues(payloads: &[AiIssuePayload], rule_prefix: &str) -> Vec<Issue> {
    payloads
        .iter()
        .map(|p| payload_to_issue(p, rule_prefix))
        .collect()
}

pub fn payload_to_issue(payload: &AiIssuePayload, rule_prefix: &str) -> Issue {
    let rule_id = if payload.rule_id.is_empty() {
        format!("{rule_prefix}/violation")
    } else {
        payload.rule_id.clone()
    };

    let file_path = if payload.file_path.is_empty() {
        "unknown".to_string()
    } else {
        payload.file_path.clone()
    };

    let line = payload.line;
    let location = Location::new(
        &file_path,
        Range::new(Position::new(line, 0), Position::new(line, 0)),
    );

    let mut metadata = Value::Object(Default::default());
    if let Some(name) = &payload.component_name {
        metadata["component_name"] = Value::String(name.clone());
    }

    Issue::builder()
        .category(IssueCategory::AiReview)
        .severity(parse_severity(&payload.severity))
        .title(&payload.title)
        .message(&payload.message)
        .location(location)
        .rule_id(rule_id)
        .confidence(0.75)
        .suggestion(payload.suggestion.clone().unwrap_or_default())
        .metadata(metadata)
        .build()
}

pub fn parse_severity(value: &str) -> Severity {
    match value.to_lowercase().as_str() {
        "info" => Severity::Info,
        "low" => Severity::Low,
        "high" => Severity::High,
        "critical" => Severity::Critical,
        _ => Severity::Medium,
    }
}

fn extract_json_object(text: &str) -> Option<&str> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    if end >= start {
        Some(&text[start..=end])
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_design_system_response() {
        let json = r#"{
            "summary": "Material 3 with custom tokens",
            "detected_design_system": "Material 3 + Acme DS",
            "confidence": 0.9,
            "issues": [{
                "title": "Inline color",
                "message": "Hardcoded Color(0xFF...)",
                "severity": "high",
                "rule_id": "coderadar/ai/design-system/inline-color",
                "file_path": "lib/widgets/btn.dart",
                "line": 10,
                "component_name": "BadButton"
            }]
        }"#;

        let parsed = parse_ai_task_response(json);
        assert_eq!(parsed.issues.len(), 1);
        assert_eq!(
            parsed.detected_design_system.as_deref(),
            Some("Material 3 + Acme DS")
        );
    }
}
