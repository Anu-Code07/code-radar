# CodeRadar MCP Documentation

CodeRadar implements the [Model Context Protocol (MCP)](https://modelcontextprotocol.io) to expose static analysis tools to AI assistants like Claude Desktop and Cursor.

## Starting the Server

```bash
coderadar mcp
```

The server communicates via JSON-RPC 2.0 over stdin/stdout.

## Available Tools

### `scan_repository`

Scan an entire repository for analyzable source files.

```json
{ "path": "/path/to/repo" }
```

### `scan_file`

Parse a single source file and return AST metadata.

```json
{ "path": "/path/to/file.rs" }
```

### `find_duplicates`

Find structurally identical code across a repository.

```json
{ "path": "/path/to/repo", "min_lines": 3 }
```

### `review_file`

Run all enabled analyzers on a file or repository.

```json
{ "path": "/path/to/file.dart" }
```

### `review_function`

Review a specific function by name.

```json
{ "path": "/path/to/file.rs", "function_name": "process_data" }
```

### `review_pr`

Review a pull request diff (AI-enhanced when provider configured).

```json
{ "diff": "diff content...", "path": "/path/to/diff.patch" }
```

### `security_review`

Security-focused scan for secrets, injection, insecure HTTP.

```json
{ "path": "/path/to/repo" }
```

### `architecture_review`

Detect Clean Architecture layer violations.

```json
{ "path": "/path/to/repo" }
```

### `flutter_review`

Flutter-specific analysis (widgets, BLoC, navigation).

```json
{ "path": "/path/to/flutter/project" }
```

### `complexity_review`

Cyclomatic complexity, method length, nesting depth.

```json
{ "path": "/path/to/repo" }
```

### `find_dead_code`

Detect functions never called in the call graph.

```json
{ "path": "/path/to/repo" }
```

### `find_unused_imports`

Find import statements not referenced in file content.

```json
{ "path": "/path/to/repo" }
```

### `find_large_widgets`

Find Flutter widgets exceeding line threshold.

```json
{ "path": "/path/to/flutter/project", "max_lines": 100 }
```

### `generate_refactor`

Generate refactoring suggestions.

```json
{ "path": "/path/to/file.rs", "goal": "extract shared logic" }
```

### `explain_issue`

Explain a specific analysis issue with context.

```json
{ "path": "/path/to/file.rs", "rule_id": "coderadar/security/hardcoded-api-key", "line": 42 }
```

### `generate_report`

Generate a full analysis report.

```json
{ "path": "/path/to/repo", "format": "sarif" }
```

## Claude Desktop Setup

1. Build CodeRadar: `cargo build --release`
2. Edit `~/Library/Application Support/Claude/claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "coderadar": {
      "command": "/absolute/path/to/target/release/coderadar",
      "args": ["mcp"]
    }
  }
}
```

3. Restart Claude Desktop

## Cursor Setup

Create `.cursor/mcp.json` in your project:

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

## Response Format

All tools return structured JSON via MCP content blocks:

```json
{
  "content": [{
    "type": "text",
    "text": "{ ... structured JSON result ... }"
  }],
  "isError": false
}
```
