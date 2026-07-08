use crate::schema::CodeRadarConfig;

/// Default configuration values.
pub fn default_config() -> CodeRadarConfig {
    CodeRadarConfig::default()
}

/// Default ignored directory patterns.
pub const DEFAULT_IGNORED_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "build",
    "dist",
    "coverage",
    ".generated",
    "Pods",
    ".gradle",
    ".dart_tool",
    ".pub-cache",
    "__pycache__",
    ".venv",
    "venv",
    ".idea",
    ".vscode",
    "vendor",
    "bin",
    "obj",
];

/// Default ignored file patterns.
pub const DEFAULT_IGNORED_FILES: &[&str] = &[
    "*.min.js",
    "*.min.css",
    "*.lock",
    "package-lock.json",
    "yarn.lock",
    "Cargo.lock",
    "pubspec.lock",
    "*.generated.dart",
    "*.g.dart",
    "*.freezed.dart",
];

/// Example coderadar.toml content for `coderadar init`.
pub const EXAMPLE_CONFIG: &str = r#"# CodeRadar configuration
# See https://github.com/coderadar/coderadar/docs/configuration.md

[general]
parallelism = 0  # 0 = number of CPU cores
min_severity = "low"

[languages]
enabled = ["rust", "dart", "typescript", "javascript", "python", "java", "kotlin", "swift", "go"]

[ignore]
paths = ["build/", "node_modules/", "target/", ".dart_tool/"]
patterns = ["*.generated.dart", "*.g.dart", "*.freezed.dart"]

[analyzers]
duplicate = true
dead_code = true
security = true
architecture = true
complexity = true
performance = true
code_smells = true
flutter = true
react = true
naming = true

[ai]
enabled = false
provider = "groq"
model = "llama-3.3-70b-versatile"
base_url = ""
api_key_env = "CODERADAR_API_KEY"
timeout_secs = 120
max_tokens = 4096

[rules]
enabled = true
path = ".coderadar/rules.md"

[embedding]
enabled = false
model = "all-MiniLM-L6-v2"
dimensions = 384
similarity_threshold = 0.85

[cache]
enabled = true
directory = ""  # empty = ~/.cache/coderadar
ttl_hours = 168
"#;
