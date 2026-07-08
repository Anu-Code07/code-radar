# Contributing to CodeRadar

## Getting Started

```bash
git clone https://github.com/coderadar/coderadar.git
cd coderadar
cargo build
cargo test
```

## Code Standards

- **No `unwrap()`** in production code — use `anyhow`, `thiserror`, or proper `Result` types
- **Clippy clean**: `cargo clippy --all-targets -- -D warnings`
- **Formatted**: `cargo fmt --all`
- **Tested**: Add unit tests for new analyzers and parsers
- **Documented**: Public APIs need doc comments

## Adding a New Analyzer

1. Create a module in `crates/coderadar-analyzers/src/`
2. Implement analysis logic returning `Vec<Issue>`
3. Register in `AnalysisEngine` in `engine.rs`
4. Add config toggle in `coderadar-config/src/schema.rs`
5. Add tests and CLI command if needed

## Adding a New Language

1. Add Tree-sitter grammar dependency to workspace `Cargo.toml`
2. Register in `crates/coderadar-parser/src/languages.rs`
3. Define extractable node types and import node types
4. Add to `Language` enum in `coderadar-core`
5. Add parser tests

## Adding an AI Provider

1. Implement `AiProvider` trait in `crates/coderadar-ai/src/providers/`
2. Register in `AiProviderRegistry`
3. Add provider name to configuration docs

## Adding an MCP Tool

1. Add tool definition in `crates/coderadar-mcp/src/tools.rs`
2. Implement handler in `crates/coderadar-mcp/src/server.rs`
3. Update MCP documentation

## Pull Request Process

1. Fork the repository
2. Create a feature branch
3. Ensure `cargo test` and `cargo clippy` pass
4. Submit PR with description of changes
