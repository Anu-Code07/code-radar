//! Configuration loading and validation for CodeRadar.

pub mod defaults;
pub mod loader;
pub mod schema;

pub use loader::ConfigLoader;
pub use schema::{AiConfig, AnalyzerConfig, CacheConfig, CodeRadarConfig, EmbeddingConfig};
