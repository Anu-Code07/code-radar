use crate::protocol::McpTool;
use serde_json::json;

/// Returns all MCP tools exposed by CodeRadar.
pub fn list_tools() -> Vec<McpTool> {
    vec![
        tool(
            "scan_repository",
            "Scan an entire repository for analyzable source files",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository root path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "scan_file",
            "Scan and parse a single source file",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "File path to scan" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "find_duplicates",
            "Find duplicate code across a repository using structural hashing",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository root path" },
                    "min_lines": { "type": "integer", "description": "Minimum lines for duplicate detection", "default": 3 }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "review_pr",
            "AI-powered pull request review with role-based prompts",
            json!({
                "type": "object",
                "properties": {
                    "diff": { "type": "string", "description": "PR diff content" },
                    "path": { "type": "string", "description": "Optional patch file path" },
                    "role": {
                        "type": "string",
                        "description": "Reviewer role",
                        "enum": [
                            "principal_engineer",
                            "staff_flutter_engineer",
                            "compiler_engineer",
                            "security_engineer",
                            "architecture_reviewer"
                        ],
                        "default": "principal_engineer"
                    }
                },
                "required": []
            }),
        ),
        tool(
            "review_file",
            "Review a single source file for issues",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "File path to review" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "review_function",
            "Review a specific function in a source file",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "File path" },
                    "function_name": { "type": "string", "description": "Function name to review" }
                },
                "required": ["path", "function_name"]
            }),
        ),
        tool(
            "architecture_review",
            "Analyze architecture violations (layer leaks, circular deps, SOLID)",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository root path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "security_review",
            "Scan for security vulnerabilities (secrets, injection, insecure HTTP)",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "flutter_review",
            "Flutter-specific analysis (widgets, BLoC, Clean Architecture)",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "complexity_review",
            "Analyze code complexity metrics",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "generate_refactor",
            "Generate refactoring suggestions for code",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "File path" },
                    "goal": { "type": "string", "description": "Refactoring goal" }
                },
                "required": ["path", "goal"]
            }),
        ),
        tool(
            "explain_issue",
            "Explain a specific analysis issue with context",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "File path" },
                    "rule_id": { "type": "string", "description": "Rule ID of the issue" },
                    "line": { "type": "integer", "description": "Line number" }
                },
                "required": ["path", "rule_id"]
            }),
        ),
        tool(
            "find_dead_code",
            "Detect unreachable and unused code",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository root path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "find_unused_imports",
            "Find unused import statements",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "find_large_widgets",
            "Find Flutter widgets exceeding size thresholds",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" },
                    "max_lines": { "type": "integer", "default": 100 }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "generate_report",
            "Generate analysis report in specified format",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository root path" },
                    "format": {
                        "type": "string",
                        "enum": ["json", "html", "markdown", "sarif", "junit"],
                        "default": "json"
                    }
                },
                "required": ["path"]
            }),
        ),
    ]
}

fn tool(name: &str, description: &str, input_schema: serde_json::Value) -> McpTool {
    McpTool {
        name: name.to_string(),
        description: description.to_string(),
        input_schema,
    }
}
