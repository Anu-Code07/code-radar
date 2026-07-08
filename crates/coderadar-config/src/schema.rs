use crate::defaults::{DEFAULT_IGNORED_DIRS, DEFAULT_IGNORED_FILES};
use coderadar_core::Language;
use serde::{Deserialize, Serialize};

/// Root configuration structure loaded from coderadar.toml.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CodeRadarConfig {
    #[serde(default)]
    pub general: GeneralConfig,
    #[serde(default)]
    pub languages: LanguagesConfig,
    #[serde(default)]
    pub ignore: IgnoreConfig,
    #[serde(default)]
    pub analyzers: AnalyzerConfig,
    #[serde(default)]
    pub ai: AiConfig,
    #[serde(default)]
    pub rules: RulesConfig,
    #[serde(default)]
    pub embedding: EmbeddingConfig,
    #[serde(default)]
    pub cache: CacheConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    #[serde(default)]
    pub parallelism: usize,
    #[serde(default = "default_min_severity")]
    pub min_severity: String,
}

fn default_min_severity() -> String {
    "low".to_string()
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            parallelism: 0,
            min_severity: default_min_severity(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguagesConfig {
    #[serde(default = "default_enabled_languages")]
    pub enabled: Vec<String>,
}

fn default_enabled_languages() -> Vec<String> {
    Language::all()
        .iter()
        .map(|l| l.as_str().to_string())
        .collect()
}

impl Default for LanguagesConfig {
    fn default() -> Self {
        Self {
            enabled: default_enabled_languages(),
        }
    }
}

impl LanguagesConfig {
    pub fn enabled_languages(&self) -> Vec<Language> {
        self.enabled
            .iter()
            .filter_map(|s| match s.to_lowercase().as_str() {
                "rust" => Some(Language::Rust),
                "python" => Some(Language::Python),
                "typescript" => Some(Language::TypeScript),
                "javascript" => Some(Language::JavaScript),
                "java" => Some(Language::Java),
                "kotlin" => Some(Language::Kotlin),
                "swift" => Some(Language::Swift),
                "go" => Some(Language::Go),
                "dart" => Some(Language::Dart),
                _ => None,
            })
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IgnoreConfig {
    #[serde(default = "default_ignored_dirs")]
    pub paths: Vec<String>,
    #[serde(default = "default_ignored_patterns")]
    pub patterns: Vec<String>,
}

fn default_ignored_dirs() -> Vec<String> {
    DEFAULT_IGNORED_DIRS
        .iter()
        .map(|s| format!("{s}/"))
        .collect()
}

fn default_ignored_patterns() -> Vec<String> {
    DEFAULT_IGNORED_FILES.iter().map(|s| s.to_string()).collect()
}

impl Default for IgnoreConfig {
    fn default() -> Self {
        Self {
            paths: default_ignored_dirs(),
            patterns: default_ignored_patterns(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzerConfig {
    #[serde(default = "default_true")]
    pub duplicate: bool,
    #[serde(default = "default_true")]
    pub dead_code: bool,
    #[serde(default = "default_true")]
    pub security: bool,
    #[serde(default = "default_true")]
    pub architecture: bool,
    #[serde(default = "default_true")]
    pub complexity: bool,
    #[serde(default = "default_true")]
    pub performance: bool,
    #[serde(default = "default_true")]
    pub code_smells: bool,
    #[serde(default = "default_true")]
    pub flutter: bool,
    #[serde(default = "default_true")]
    pub react: bool,
    #[serde(default = "default_true")]
    pub naming: bool,
}

fn default_true() -> bool {
    true
}

impl Default for AnalyzerConfig {
    fn default() -> Self {
        Self {
            duplicate: true,
            dead_code: true,
            security: true,
            architecture: true,
            complexity: true,
            performance: true,
            code_smells: true,
            flutter: true,
            react: true,
            naming: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_ai_provider")]
    pub provider: String,
    #[serde(default = "default_ai_model")]
    pub model: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default = "default_api_key_env")]
    pub api_key_env: String,
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,
}

fn default_ai_provider() -> String {
    "ollama".to_string()
}

fn default_ai_model() -> String {
    "llama3.2".to_string()
}

fn default_api_key_env() -> String {
    "CODERADAR_API_KEY".to_string()
}

fn default_timeout() -> u64 {
    120
}

fn default_max_tokens() -> u32 {
    4096
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: default_ai_provider(),
            model: default_ai_model(),
            base_url: String::new(),
            api_key_env: default_api_key_env(),
            timeout_secs: default_timeout(),
            max_tokens: default_max_tokens(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RulesConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_rules_path")]
    pub path: String,
}

fn default_rules_path() -> String {
    ".coderadar/rules.md".to_string()
}

impl Default for RulesConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            path: default_rules_path(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_embedding_model")]
    pub model: String,
    #[serde(default = "default_dimensions")]
    pub dimensions: usize,
    #[serde(default = "default_similarity_threshold")]
    pub similarity_threshold: f32,
}

fn default_embedding_model() -> String {
    "all-MiniLM-L6-v2".to_string()
}

fn default_dimensions() -> usize {
    384
}

fn default_similarity_threshold() -> f32 {
    0.85
}

impl Default for EmbeddingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            model: default_embedding_model(),
            dimensions: default_dimensions(),
            similarity_threshold: default_similarity_threshold(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub directory: String,
    #[serde(default = "default_ttl")]
    pub ttl_hours: u64,
}

fn default_ttl() -> u64 {
    168
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            directory: String::new(),
            ttl_hours: default_ttl(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_deserializes() {
        let config: CodeRadarConfig = toml::from_str("").unwrap_or_default();
        assert!(config.analyzers.duplicate);
        assert!(!config.ai.enabled);
    }

    #[test]
    fn enabled_languages_parses() {
        let config = LanguagesConfig {
            enabled: vec!["rust".into(), "dart".into()],
        };
        let langs = config.enabled_languages();
        assert_eq!(langs.len(), 2);
        assert!(langs.contains(&Language::Rust));
        assert!(langs.contains(&Language::Dart));
    }
}
