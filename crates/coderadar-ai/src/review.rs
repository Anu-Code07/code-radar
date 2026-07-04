//! High-level AI review orchestration.

use crate::provider::{AiReviewRequest, ReviewRole};
use crate::registry::AiProviderRegistry;
use crate::role_prompts::{role_label, role_system_prompt};
use coderadar_config::CodeRadarConfig;
use coderadar_core::{CodeRadarError, Issue, IssueCategory, IssueId, ReviewResult, Severity};

/// Review a pull request diff using the configured AI provider.
pub async fn review_pr(
    config: &CodeRadarConfig,
    diff: &str,
    role: ReviewRole,
    file_path: Option<&str>,
) -> Result<ReviewResult, CodeRadarError> {
    if diff.trim().is_empty() {
        return Err(CodeRadarError::AiProvider(
            "Diff is empty; nothing to review".to_string(),
        ));
    }

    if !config.ai.enabled {
        return Ok(static_diff_review(diff, role));
    }

    let registry = AiProviderRegistry::from_config(&config.ai)?;
    let provider = registry
        .default_provider(&config.ai)
        .ok_or_else(|| CodeRadarError::AiProvider("No AI provider configured".to_string()))?;

    let request = AiReviewRequest {
        diff: diff.to_string(),
        file_path: file_path.map(|s| s.to_string()),
        role,
        context: Some(build_review_context(diff, role)),
    };

    match provider.review(&request).await {
        Ok(mut result) => {
            if result.summary.is_empty() {
                result.summary = format!(
                    "Review by {} ({} bytes of diff)",
                    role_label(role),
                    diff.len()
                );
            }
            Ok(result)
        }
        Err(err) => {
            tracing::warn!(error = %err, "AI review failed; falling back to static analysis");
            Ok(static_diff_review(diff, role))
        }
    }
}

/// Build enriched context with role-specific instructions.
pub fn build_review_context(diff: &str, role: ReviewRole) -> String {
    format!(
        "{}\n\nReview role: {}\nDiff size: {} bytes\n",
        role_system_prompt(role),
        role_label(role),
        diff.len()
    )
}

/// Static fallback when AI is disabled or unavailable.
pub fn static_diff_review(diff: &str, role: ReviewRole) -> ReviewResult {
    let mut non_blocking = Vec::new();
    let mut suggestions = Vec::new();

    if diff.contains("TODO") || diff.contains("FIXME") {
        non_blocking.push(make_static_issue(
            "Unresolved TODO/FIXME in diff",
            "The diff introduces or retains TODO/FIXME markers",
            "coderadar/review/todo-in-diff",
            Severity::Low,
        ));
    }

    if diff.contains("println!") || diff.contains("print(") {
        non_blocking.push(make_static_issue(
            "Debug print in diff",
            "Consider using structured logging instead of print statements",
            "coderadar/review/debug-print",
            Severity::Low,
        ));
    }

    if diff.contains("unsafe ")
        && matches!(
            role,
            ReviewRole::SecurityEngineer | ReviewRole::CompilerEngineer
        )
    {
        non_blocking.push(make_static_issue(
            "Unsafe code in diff",
            "Review unsafe blocks for memory safety and invariants",
            "coderadar/review/unsafe-code",
            Severity::Medium,
        ));
    }

    if diff.contains("setState(") && diff.contains("await ") {
        non_blocking.push(make_static_issue(
            "Potential BuildContext after await",
            "Flutter diff may use context after async gap",
            "coderadar/review/context-after-await",
            Severity::High,
        ));
    }

    suggestions.push(make_static_issue(
        "Enable AI for deeper review",
        "Set [ai] enabled = true and configure a provider for comprehensive PR review",
        "coderadar/review/ai-disabled",
        Severity::Info,
    ));

    ReviewResult {
        blocking_issues: Vec::new(),
        non_blocking_issues: non_blocking,
        suggestions,
        summary: format!(
            "Static review by {} (AI disabled or unavailable). {} bytes analyzed.",
            role_label(role),
            diff.len()
        ),
        confidence: 0.4,
    }
}

fn make_static_issue(title: &str, message: &str, rule_id: &str, severity: Severity) -> Issue {
    Issue {
        id: IssueId::new(),
        category: IssueCategory::AiReview,
        severity,
        title: title.to_string(),
        message: message.to_string(),
        location: coderadar_core::Location::new(
            "diff",
            coderadar_core::Range::new(
                coderadar_core::Position::new(0, 0),
                coderadar_core::Position::new(0, 1),
            ),
        ),
        rule_id: rule_id.to_string(),
        confidence: 0.6,
        suggestion: None,
        code_example: None,
        related_locations: Vec::new(),
        metadata: serde_json::json!({}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_review_flags_todo() {
        let result = static_diff_review("+ // TODO: fix later", ReviewRole::PrincipalEngineer);
        assert!(!result.non_blocking_issues.is_empty());
    }

    #[test]
    fn static_review_empty_diff_errors() {
        let config = CodeRadarConfig::default();
        let rt = tokio::runtime::Runtime::new().unwrap();
        let err = rt.block_on(review_pr(&config, "", ReviewRole::PrincipalEngineer, None));
        assert!(err.is_err());
    }
}
