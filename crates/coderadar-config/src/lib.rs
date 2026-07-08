//! Configuration loading and validation for CodeRadar.

pub mod defaults;
pub mod loader;
pub mod rules;
pub mod schema;

pub use loader::ConfigLoader;
pub use rules::{load_project_rules, init_rules, ProjectRules, DEFAULT_RULES_PATH, EXAMPLE_RULES};
pub use schema::{
    AiConfig, AnalyzerConfig, CacheConfig, CodeRadarConfig, EmbeddingConfig, RulesConfig,
};
