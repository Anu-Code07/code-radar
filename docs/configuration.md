# CodeRadar Configuration Guide

Configuration is loaded from `coderadar.toml` in the project root. Run `coderadar init` to generate an example file.

## Full Reference

```toml
[general]
# Number of parallel threads (0 = number of CPU cores)
parallelism = 0
# Minimum severity to report: info, low, medium, high, critical
min_severity = "low"

[languages]
# Enabled languages for analysis
enabled = ["rust", "dart", "typescript", "javascript", "python", "java", "kotlin", "swift", "go"]

[ignore]
# Additional paths to ignore (beyond .gitignore)
paths = ["build/", "node_modules/", "target/", ".dart_tool/"]
# File patterns to ignore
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
naming = true

[ai]
enabled = false
provider = "ollama"        # ollama, groq, openrouter
model = "llama3.2"
base_url = "http://localhost:11434"
api_key_env = "CODERADAR_API_KEY"
timeout_secs = 120
max_tokens = 4096

[embedding]
enabled = false
model = "all-MiniLM-L6-v2"
dimensions = 384
similarity_threshold = 0.85

[cache]
enabled = true
directory = ""             # empty = ~/.cache/coderadar
ttl_hours = 168
```

## AI Provider Setup

### Ollama (Local, Free)

```bash
# Install Ollama and pull a model
ollama pull llama3.2

# Configure
[ai]
enabled = true
provider = "ollama"
model = "llama3.2"
base_url = "http://localhost:11434"
```

### Groq (Cloud, Free Tier)

```bash
export CODERADAR_API_KEY="your-groq-api-key"

[ai]
enabled = true
provider = "groq"
model = "llama-3.3-70b-versatile"
```

### OpenRouter

```bash
export CODERADAR_API_KEY="your-openrouter-key"

[ai]
enabled = true
provider = "openrouter"
model = "meta-llama/llama-3.2-3b-instruct:free"
```

## Environment Variables

| Variable | Description |
|----------|-------------|
| `CODERADAR_API_KEY` | API key for Groq/OpenRouter |
| `RUST_LOG` | Log level override (e.g., `coderadar=debug`) |
