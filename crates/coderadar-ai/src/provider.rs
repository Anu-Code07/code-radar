use async_trait::async_trait;
use coderadar_core::{CodeRadarError, Issue, ReviewResult};
use serde::{Deserialize, Serialize};

/// Role for AI code review prompts.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewRole {
    PrincipalEngineer,
    StaffFlutterEngineer,
    CompilerEngineer,
    SecurityEngineer,
    ArchitectureReviewer,
}

/// Request for AI-powered code analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiAnalysisRequest {
    pub code: String,
    pub language: String,
    pub file_path: String,
    pub context: Option<String>,
}

/// Response from AI analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiAnalysisResponse {
    pub issues: Vec<Issue>,
    pub summary: String,
    pub confidence: f32,
    pub refactoring_suggestion: Option<String>,
}

/// Request for AI code review.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiReviewRequest {
    pub diff: String,
    pub file_path: Option<String>,
    pub role: ReviewRole,
    pub context: Option<String>,
}

/// Trait for AI provider adapters.
/// Implement this trait to add support for new LLM providers.
#[async_trait]
pub trait AiProvider: Send + Sync {
    /// Provider identifier (e.g., "groq", "ollama").
    fn name(&self) -> &str;

    /// Check if the provider is available and configured.
    async fn health_check(&self) -> Result<bool, CodeRadarError>;

    /// Analyze code for issues.
    async fn analyze(&self, request: &AiAnalysisRequest) -> Result<AiAnalysisResponse, CodeRadarError>;

    /// Review a code diff or PR.
    async fn review(&self, request: &AiReviewRequest) -> Result<ReviewResult, CodeRadarError>;

    /// Explain a specific issue.
    async fn explain_issue(&self, issue: &Issue, code: &str) -> Result<String, CodeRadarError>;

    /// Generate refactoring suggestion.
    async fn generate_refactor(
        &self,
        code: &str,
        language: &str,
        goal: &str,
    ) -> Result<String, CodeRadarError>;

    /// Send a raw prompt and return the model response text.
    async fn complete(&self, prompt: &str) -> Result<String, CodeRadarError>;
}
