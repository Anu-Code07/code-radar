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
            "AI-powered pull request review",
            json!({
                "type": "object",
                "properties": {
                    "diff": { "type": "string", "description": "PR diff content" },
                    "path": { "type": "string", "description": "Optional patch file path" }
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
            "Flutter-specific analysis (widgets, BLoC, Riverpod, Clean Architecture)",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "flutter_clean_arch_review",
            "Detect Flutter Clean Architecture layer violations (presentation/domain/data)",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "flutter_bloc_review",
            "Detect BLoC/Cubit pattern violations in Flutter projects",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "flutter_riverpod_review",
            "Detect Riverpod provider and state management violations",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "react_review",
            "React/TypeScript frontend analysis (components, hooks, patterns)",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "react_hooks_review",
            "Detect React Rules of Hooks violations and hook anti-patterns",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "react_clean_arch_review",
            "Detect React feature-sliced / clean architecture violations",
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
            "custom_rules_review",
            "AI review of UI code against .coderadar/rules.md custom team rules",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "design_system_review",
            "Detect design system and find widgets/components not following it",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" },
                    "hints": { "type": "string", "description": "Optional design system hint" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "accessibility_review",
            "AI accessibility (a11y) review for Flutter/React UI",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "ui_consistency_review",
            "Find inconsistent UI patterns across components",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "component_inventory",
            "Inventory and categorize all UI components/widgets",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "i18n_review",
            "Find hardcoded strings and localization/i18n issues",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "performance_review",
            "AI UI performance review (rebuilds, heavy build, missing memo)",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "responsive_review",
            "Find responsive layout issues and hardcoded dimensions",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "error_states_review",
            "Find missing loading, error, and empty UI states",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "navigation_review",
            "Review navigation patterns and route anti-patterns",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "state_management_review",
            "Review BLoC/Riverpod/Redux state management in UI and state files",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "security_ui_review",
            "Find UI security issues (PII, tokens, sensitive data in widgets)",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "api_usage_review",
            "Find API integration anti-patterns in presentation layer",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
                },
                "required": ["path"]
            }),
        ),
        tool(
            "test_gap_review",
            "Find widgets/components missing tests or shallow test coverage",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repository or file path" }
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
