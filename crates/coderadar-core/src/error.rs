use thiserror::Error;

/// Unified error type for CodeRadar operations.
#[derive(Debug, Error)]
pub enum CodeRadarError {
    #[error("configuration error: {0}")]
    Config(String),

    #[error("IO error at {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("parse error in {path}: {message}")]
    Parse { path: String, message: String },

    #[error("unsupported language: {0}")]
    UnsupportedLanguage(String),

    #[error("analysis error: {0}")]
    Analysis(String),

    #[error("AI provider error: {0}")]
    AiProvider(String),

    #[error("cache error: {0}")]
    Cache(String),

    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("{0}")]
    Other(String),
}

pub type CodeRadarResult<T> = Result<T, CodeRadarError>;
