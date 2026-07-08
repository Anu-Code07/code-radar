use crate::prompts::{
    accessibility_prompt, component_inventory_prompt, custom_rules_prompt, design_system_prompt,
    ui_consistency_prompt,
};
use crate::provider::{AiReviewRequest, ReviewRole};
use crate::registry::AiProviderRegistry;
use crate::response::{
    ai_payloads_to_issues, parse_ai_task_response, AiTaskResponse,
};
use crate::ui_files::{batch_snippets, collect_ui_snippets, UiFileSnippet};
use coderadar_config::{load_project_rules, CodeRadarConfig, ProjectRules};
use coderadar_core::{CodeRadarError, Issue, ParsedFile, ReviewResult};
use std::sync::Arc;

/// High-level AI analysis engine wired to configured LLM providers.
pub struct AiEngine {
    registry: AiProviderRegistry,
    config: CodeRadarConfig,
}

/// Result of an AI task over UI files.
#[derive(Debug, Clone)]
pub struct AiTaskResult {
    pub summary: String,
    pub confidence: f32,
    pub detected_design_system: Option<String>,
    pub theme_tokens: Vec<String>,
    pub issues: Vec<Issue>,
    pub files_reviewed: usize,
    pub rules_path: Option<String>,
}

impl AiEngine {
    pub fn try_new(config: &CodeRadarConfig) -> Result<Self, CodeRadarError> {
        let registry = AiProviderRegistry::from_config(&config.ai)?;
        Ok(Self {
            registry,
            config: config.clone(),
        })
    }

    pub fn provider_name(&self) -> Option<String> {
        self.registry
            .default_provider(&self.config.ai)
            .map(|p| p.name().to_string())
    }

    pub fn require_ai(&self) -> Result<Arc<dyn crate::provider::AiProvider>, CodeRadarError> {
        if !self.config.ai.enabled {
            return Err(CodeRadarError::AiProvider(
                "AI is disabled. Set [ai] enabled = true in coderadar.toml and configure a provider (e.g. groq).".into(),
            ));
        }

        self.registry
            .default_provider(&self.config.ai)
            .ok_or_else(|| {
                CodeRadarError::AiProvider(format!(
                    "No AI provider available for '{}'. Set {} for Groq/OpenRouter or run Ollama locally.",
                    self.config.ai.provider, self.config.ai.api_key_env
                ))
            })
    }

    pub async fn review_pr(&self, diff: &str, role: ReviewRole) -> Result<ReviewResult, CodeRadarError> {
        let provider = self.require_ai()?;
        let mut context = None;

        if self.config.rules.enabled {
            if let Some(rules) = self.load_rules(&std::env::current_dir().unwrap_or_default()) {
                context = Some(format!("Team custom rules:\n{}", rules.content));
            }
        }

        provider
            .review(&AiReviewRequest {
                diff: diff.to_string(),
                file_path: None,
                role,
                context,
            })
            .await
    }

    pub async fn explain_issue(&self, issue: &Issue, code: &str) -> Result<String, CodeRadarError> {
        let provider = self.require_ai()?;
        provider.explain_issue(issue, code).await
    }

    pub async fn generate_refactor(
        &self,
        code: &str,
        language: &str,
        goal: &str,
    ) -> Result<String, CodeRadarError> {
        let provider = self.require_ai()?;
        provider.generate_refactor(code, language, goal).await
    }

    pub async fn custom_rules_review(
        &self,
        root: &std::path::Path,
        files: &[ParsedFile],
    ) -> Result<AiTaskResult, CodeRadarError> {
        let rules = self
            .load_rules(root)
            .ok_or_else(|| CodeRadarError::AiProvider(format!(
                "No custom rules found. Create {} via `coderadar init`.",
                self.config.rules.path
            )))?;

        self.run_ui_task(
            files,
            |batch| custom_rules_prompt(&rules.content, batch),
            "coderadar/ai/custom-rules",
            Some(rules.path.display().to_string()),
        )
        .await
    }

    pub async fn design_system_review(
        &self,
        files: &[ParsedFile],
        hints: Option<&str>,
    ) -> Result<AiTaskResult, CodeRadarError> {
        self.run_ui_task(
            files,
            |batch| design_system_prompt(batch, hints),
            "coderadar/ai/design-system",
            None,
        )
        .await
    }

    pub async fn accessibility_review(&self, files: &[ParsedFile]) -> Result<AiTaskResult, CodeRadarError> {
        self.run_ui_task(
            files,
            accessibility_prompt,
            "coderadar/ai/accessibility",
            None,
        )
        .await
    }

    pub async fn ui_consistency_review(&self, files: &[ParsedFile]) -> Result<AiTaskResult, CodeRadarError> {
        self.run_ui_task(
            files,
            ui_consistency_prompt,
            "coderadar/ai/ui-consistency",
            None,
        )
        .await
    }

    pub async fn component_inventory(&self, files: &[ParsedFile]) -> Result<AiTaskResult, CodeRadarError> {
        self.run_ui_task(
            files,
            component_inventory_prompt,
            "coderadar/ai/component-inventory",
            None,
        )
        .await
    }

    fn load_rules(&self, root: &std::path::Path) -> Option<ProjectRules> {
        if !self.config.rules.enabled {
            return None;
        }
        load_project_rules(root, &self.config.rules.path)
    }

    async fn run_ui_task<F>(
        &self,
        files: &[ParsedFile],
        prompt_fn: F,
        rule_prefix: &str,
        rules_path: Option<String>,
    ) -> Result<AiTaskResult, CodeRadarError>
    where
        F: Fn(&[UiFileSnippet]) -> String,
    {
        let provider = self.require_ai()?;
        let snippets = collect_ui_snippets(files);

        if snippets.is_empty() {
            return Ok(AiTaskResult {
                summary: "No UI files (Flutter widgets or React components) found to review.".into(),
                confidence: 1.0,
                detected_design_system: None,
                theme_tokens: Vec::new(),
                issues: Vec::new(),
                files_reviewed: 0,
                rules_path,
            });
        }

        let batches = batch_snippets(&snippets);
        let mut merged = AiTaskResponse {
            summary: String::new(),
            confidence: 0.0,
            detected_design_system: None,
            theme_tokens: Vec::new(),
            issues: Vec::new(),
        };

        for batch in &batches {
            let prompt = prompt_fn(batch);
            let response = provider.complete(&prompt).await?;
            let parsed = parse_ai_task_response(&response);

            if merged.summary.is_empty() {
                merged.summary = parsed.summary;
            }
            merged.confidence = merged.confidence.max(parsed.confidence);
            if merged.detected_design_system.is_none() {
                merged.detected_design_system = parsed.detected_design_system;
            }
            merged.theme_tokens.extend(parsed.theme_tokens);
            merged.issues.extend(parsed.issues);
        }

        let issues = ai_payloads_to_issues(&merged.issues, rule_prefix);

        Ok(AiTaskResult {
            summary: merged.summary,
            confidence: merged.confidence,
            detected_design_system: merged.detected_design_system,
            theme_tokens: merged.theme_tokens,
            issues,
            files_reviewed: snippets.len(),
            rules_path,
        })
    }
}

pub fn merge_review_with_rules_hint(result: &ReviewResult, rules: Option<&ProjectRules>) -> ReviewResult {
    let mut summary = result.summary.clone();
    if let Some(rules) = rules {
        summary.push_str(&format!(
            "\n\n(Custom rules from {} were included in review context.)",
            rules.path.display()
        ));
    }
    ReviewResult {
        summary,
        ..result.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_requires_ai_enabled() {
        let config = CodeRadarConfig::default();
        let engine = AiEngine::try_new(&config).unwrap();
        assert!(engine.require_ai().is_err());
    }
}
