//! AI provider adapters for semantic analysis.

pub mod provider;
pub mod providers;
pub mod registry;
pub mod review;
pub mod role_prompts;

pub use provider::{
    AiAnalysisRequest, AiAnalysisResponse, AiProvider, AiReviewRequest, ReviewRole,
};
pub use registry::AiProviderRegistry;
pub use review::{build_review_context, review_pr, static_diff_review};
pub use role_prompts::{role_label, role_system_prompt};
