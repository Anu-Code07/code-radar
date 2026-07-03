# CodeRadar Architecture

## Overview

CodeRadar is a modular static analysis platform built as a Rust Cargo workspace. Each crate has a single responsibility and communicates through well-defined domain types in `coderadar-core`.

## Design Principles

1. **Offline-first**: All deterministic analysis works without network access
2. **Incremental**: Only re-analyze changed files via content hashing
3. **Parallel**: Rayon-based parallelism for scan, parse, and analyze phases
4. **Extensible**: Trait-based AI providers and analyzer plugins
5. **CI-ready**: SARIF, JUnit, GitHub/GitLab annotation output formats

## Data Flow

```
Repository → Scanner → Parser → Analyzers → Report
                ↓         ↓         ↓
              Cache    Cache     Cache
```

### Phase 1: Scan

`coderadar-scanner` walks the repository using the `ignore` crate:
- Respects `.gitignore`, `analysis_options.yaml`, `package.json`, `Cargo.toml`
- Excludes `node_modules/`, `target/`, `build/`, `.dart_tool/`, etc.
- Filters by enabled languages and file size
- Computes BLAKE3 content hash per file

### Phase 2: Parse

`coderadar-parser` uses Tree-sitter for multi-language AST parsing:
- Extracts functions, classes, widgets, imports, exports
- Builds symbol tables, call graphs, dependency graphs
- Normalizes source (strips names, literals, comments) for structural comparison
- Generates BLAKE3 structural hashes per code unit

### Phase 3: Analyze

`coderadar-analyzers` runs enabled analysis engines:

| Analyzer | Method | Output |
|----------|--------|--------|
| Duplicate | Structural hash clustering | `IssueCategory::Duplicate` |
| Security | Regex pattern matching | `IssueCategory::Security` |
| Complexity | Metrics calculation | `IssueCategory::Complexity` |
| Dead code | Call-graph reachability from entry points | `IssueCategory::DeadCode` |
| Architecture | Import graph analysis | Layer violations |
| Flutter | Dart-specific heuristics | Widget/BLoC issues |

### Phase 4: Report

`coderadar-reports` formats results for humans and CI systems.

## Core Domain Types

```rust
// Issue — a single finding
Issue { id, category, severity, title, message, location, rule_id, confidence }

// ExtractedUnit — code fragment for duplicate detection
ExtractedUnit { structural_hash, normalized_source, kind, language, ... }

// ParsedFile — fully parsed source file
ParsedFile { symbol_table, extracted_units, call_graph, dependency_graph }

// AnalysisReport — complete scan result
AnalysisReport { issues, files_analyzed, lines_analyzed, duration_ms }
```

## AI Provider Architecture

```rust
#[async_trait]
pub trait AiProvider: Send + Sync {
    fn name(&self) -> &str;
    async fn health_check(&self) -> Result<bool, CodeRadarError>;
    async fn analyze(&self, request: &AiAnalysisRequest) -> Result<AiAnalysisResponse, CodeRadarError>;
    async fn review(&self, request: &AiReviewRequest) -> Result<ReviewResult, CodeRadarError>;
    async fn explain_issue(&self, issue: &Issue, code: &str) -> Result<String, CodeRadarError>;
    async fn generate_refactor(&self, code: &str, language: &str, goal: &str) -> Result<String, CodeRadarError>;
}
```

Implement this trait to add new providers. Register via `AiProviderRegistry`.

## MCP Protocol

`coderadar-mcp` implements JSON-RPC 2.0 over stdio per the Model Context Protocol spec:
- `initialize` → server capabilities
- `tools/list` → 16 analysis tools
- `tools/call` → execute tool, return structured JSON

## Duplicate Detection Algorithm

1. Parse all files, extract code units (functions, methods, classes, widgets)
2. Normalize each unit: replace identifiers with `VAR`, literals with `L`, collapse whitespace
3. Compute BLAKE3 hash of normalized source → `structural_hash`
4. Group units by hash → clusters with 2+ members are duplicates
5. (Optional) Semantic pass: embed normalized source, nearest-neighbor search, AI confirmation

## Dead Code Detection Algorithm

1. Index all callable symbols repository-wide with qualified IDs (`file::symbol`)
2. Merge per-file call graphs into a global graph with import-aware callee resolution
3. Identify entry points: `main`, `runApp`, tests, `pub` API, framework hooks (`build`, `initState`)
4. BFS/DFS reachability from all entry points
5. Unreachable symbols → dead code issues; unused imports detected separately

## Cache Strategy

`coderadar-cache` stores per-file entries keyed by path + content hash:
- Cache hit: skip parse and analyze for unchanged files
- Cache miss: full analysis, store results
- TTL-based expiration (default 168 hours)
- Persisted to `~/.cache/coderadar/index.json`
