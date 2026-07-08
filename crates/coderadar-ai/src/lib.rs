//! AI provider adapters for semantic analysis.

pub mod engine;
pub mod prompts;
pub mod provider;
pub mod providers;
pub mod registry;
pub mod response;
pub mod ui_files;

pub use engine::{AiEngine, AiTaskResult};
pub use provider::{AiAnalysisRequest, AiAnalysisResponse, AiProvider, AiReviewRequest, ReviewRole};
pub use registry::AiProviderRegistry;
pub use response::{parse_ai_task_response, parse_review_response};
