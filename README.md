# CodeRadar

**AI-Powered Static Analysis & Code Reuse CLI** — built in Rust for production-scale codebases.

CodeRadar analyzes entire repositories to detect duplicate code, security issues, architecture violations, complexity problems, and more. It works **offline** for deterministic analysis and optionally integrates with free LLMs for semantic reasoning.

## Features

- **Multi-language support**: Rust, Dart, TypeScript, JavaScript, Python, Java, Kotlin, Swift, Go
- **Deterministic duplicate detection** via normalized AST structural hashing
- **Security scanning**: hardcoded secrets, JWT, insecure HTTP, SQL injection patterns
- **Complexity analysis**: cyclomatic/cognitive complexity, method length, nesting depth
- **Architecture review**: layer violations, circular dependencies (Clean Architecture)
- **Flutter analyzer**: large widgets, context-after-await, BLoC patterns
- **MCP server**: 16 tools for Claude Desktop and Cursor integration
- **Report formats**: Console, JSON, HTML, Markdown, SARIF, JUnit, GitHub/GitLab/Azure annotations
- **Incremental cache**: BLAKE3 content hashing for changed-file-only reanalysis
- **AI providers**: Ollama, Groq, OpenRouter (extensible trait-based architecture)

## Quick Start

```bash
# Build
cargo build --release

# Initialize configuration
cargo run -p coderadar-cli -- init

# Scan a repository
cargo run -p coderadar-cli -- scan .

# Find duplicate code
cargo run -p coderadar-cli -- duplicate .

# Security scan
cargo run -p coderadar-cli -- security .

# Generate SARIF report for CI
cargo run -p coderadar-cli -- report sarif . -o report.sarif

# Check installation
cargo run -p coderadar-cli -- doctor

# Start MCP server (for Claude Desktop / Cursor)
cargo run -p coderadar-cli -- mcp
```

## CLI Commands

| Command | Description |
|---------|-------------|
| `coderadar scan .` | Scan repository for analyzable files |
| `coderadar review file.dart` | Review a single file |
| `coderadar review-pr diff.patch` | Review a pull request diff |
| `coderadar duplicate .` | Find duplicate code |
| `coderadar architecture .` | Detect architecture violations |
| `coderadar flutter .` | Flutter-specific analysis |
| `coderadar complexity .` | Code complexity metrics |
| `coderadar security .` | Security vulnerability scan |
| `coderadar deadcode .` | Find unused/dead code |
| `coderadar explain file.dart --rule <id>` | Explain a specific issue |
| `coderadar report json .` | Generate JSON report |
| `coderadar report html . -o report.html` | Generate HTML report |
| `coderadar report sarif .` | Generate SARIF for CI |
| `coderadar cache clear` | Clear analysis cache |
| `coderadar doctor` | Check installation |
| `coderadar benchmark .` | Performance benchmarks |
| `coderadar init` | Create `coderadar.toml` |
| `coderadar mcp` | Start MCP server |

## MCP Integration

CodeRadar exposes 16 MCP tools via JSON-RPC 2.0 over stdio:

- `scan_repository`, `scan_file`, `find_duplicates`
- `review_pr`, `review_file`, `review_function`
- `architecture_review`, `security_review`, `flutter_review`, `complexity_review`
- `generate_refactor`, `explain_issue`
- `find_dead_code`, `find_unused_imports`, `find_large_widgets`
- `generate_report`

### Claude Desktop Configuration

Add to `~/Library/Application Support/Claude/claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "coderadar": {
      "command": "/path/to/coderadar",
      "args": ["mcp"]
    }
  }
}
```

### Cursor Configuration

Add to `.cursor/mcp.json`:

```json
{
  "mcpServers": {
    "coderadar": {
      "command": "coderadar",
      "args": ["mcp"]
    }
  }
}
```

See [docs/mcp.md](docs/mcp.md) for full MCP documentation.

## Configuration

Create `coderadar.toml` in your project root (or run `coderadar init`):

```toml
[general]
parallelism = 0  # 0 = CPU cores
min_severity = "low"

[languages]
enabled = ["rust", "dart", "typescript", "javascript", "python"]

[analyzers]
duplicate = true
security = true
complexity = true
flutter = true

[ai]
enabled = false
provider = "ollama"
model = "llama3.2"
base_url = "http://localhost:11434"

[cache]
enabled = true
ttl_hours = 168
```

See [docs/configuration.md](docs/configuration.md) for all options.

## Architecture

CodeRadar uses a **Cargo workspace** with clean architecture separation:

```
crates/
├── coderadar-core/       # Domain types, issues, symbols
├── coderadar-config/     # TOML configuration
├── coderadar-scanner/    # Repository walker (ignore crate)
├── coderadar-parser/     # Tree-sitter multi-language parser
├── coderadar-analyzers/  # Duplicate, security, complexity engines
├── coderadar-embedding/  # Semantic similarity (vector search)
├── coderadar-ai/         # LLM provider adapters (trait-based)
├── coderadar-mcp/        # Model Context Protocol server
├── coderadar-reports/    # JSON, HTML, SARIF, JUnit reports
├── coderadar-cache/      # Incremental BLAKE3 cache
└── coderadar-cli/        # CLI binary
```

See [docs/architecture.md](docs/architecture.md) for detailed design documentation.

## Development

```bash
# Run all tests (41 tests)
cargo test

# Lint (clippy clean)
cargo clippy --all-targets -- -D warnings

# Format
cargo fmt --all

# Benchmark
cargo run -p coderadar-cli -- benchmark .
```

## License

Licensed under MIT OR Apache-2.0.
