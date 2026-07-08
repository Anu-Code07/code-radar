use crate::ai_helpers::{
    ai_engine, find_issue_in_result, load_config_for_path, load_parsed_for_path,
    parse_role, repo_root, review_result_json, task_result_json,
};
use crate::protocol::{
    error_codes, JsonRpcRequest, JsonRpcResponse, ServerCapabilities, ServerInfo, ToolsCapability,
    PROTOCOL_VERSION,
};
use crate::tools::list_tools;
use coderadar_analyzers::{
    AnalysisEngine, AnalysisOptions, ArchitectureAnalyzer, BlocAnalyzer, DuplicateDetector,
    ReactAnalyzer, RiverpodAnalyzer,
};
use coderadar_config::{AnalyzerConfig, ConfigLoader, CodeRadarConfig};
use coderadar_parser::ParseEngine;
use coderadar_reports::{ReportFormat, ReportGenerator};
use coderadar_scanner::RepositoryScanner;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use tracing::{error, info};

/// MCP server handling JSON-RPC over stdio.
pub struct McpServer {
    #[allow(dead_code)]
    config: CodeRadarConfig,
    initialized: bool,
}

impl McpServer {
    pub fn new(config: CodeRadarConfig) -> Self {
        Self {
            config,
            initialized: false,
        }
    }

    pub fn with_default_config() -> Self {
        Self::new(CodeRadarConfig::default())
    }

    /// Process a single JSON-RPC request and return the response.
    pub async fn handle_request(&mut self, request: JsonRpcRequest) -> JsonRpcResponse {
        let id = request.id.clone();

        match request.method.as_str() {
            "initialize" => self.handle_initialize(id, &request.params),
            "initialized" | "notifications/initialized" => {
                self.initialized = true;
                JsonRpcResponse::success(id, json!({}))
            }
            "tools/list" => self.handle_tools_list(id),
            "tools/call" => self.handle_tools_call(id, &request.params).await,
            "ping" => JsonRpcResponse::success(id, json!({})),
            _ => JsonRpcResponse::error(
                id,
                error_codes::METHOD_NOT_FOUND,
                format!("Method not found: {}", request.method),
            ),
        }
    }

    fn handle_initialize(&mut self, id: Option<Value>, _params: &Value) -> JsonRpcResponse {
        JsonRpcResponse::success(
            id,
            json!({
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": ServerCapabilities {
                    tools: ToolsCapability { list_changed: false },
                },
                "serverInfo": ServerInfo {
                    name: "coderadar".to_string(),
                    version: env!("CARGO_PKG_VERSION").to_string(),
                }
            }),
        )
    }

    fn handle_tools_list(&self, id: Option<Value>) -> JsonRpcResponse {
        let tools = list_tools();
        JsonRpcResponse::success(id, json!({ "tools": tools }))
    }

    async fn handle_tools_call(&self, id: Option<Value>, params: &Value) -> JsonRpcResponse {
        let tool_name = params
            .get("name")
            .and_then(|n| n.as_str())
            .unwrap_or("");
        let arguments = params
            .get("arguments")
            .cloned()
            .unwrap_or(json!({}));

        info!(tool = tool_name, "MCP tool call");

        match self.execute_tool(tool_name, &arguments).await {
            Ok(result) => JsonRpcResponse::success(
                id,
                json!({
                    "content": [{
                        "type": "text",
                        "text": serde_json::to_string_pretty(&result).unwrap_or_default()
                    }],
                    "isError": false
                }),
            ),
            Err(e) => {
                error!(tool = tool_name, error = %e, "tool execution failed");
                JsonRpcResponse::success(
                    id,
                    json!({
                        "content": [{
                            "type": "text",
                            "text": format!("Error: {e}")
                        }],
                        "isError": true
                    }),
                )
            }
        }
    }

    async fn execute_tool(&self, name: &str, args: &Value) -> Result<Value, String> {
        match name {
            "scan_repository" => self.tool_scan_repository(args).await,
            "scan_file" => self.tool_scan_file(args).await,
            "find_duplicates" => self.tool_find_duplicates(args).await,
            "review_file" => self.tool_review_file(args).await,
            "security_review" => self.tool_security_review(args).await,
            "complexity_review" => self.tool_complexity_review(args).await,
            "generate_report" => self.tool_generate_report(args).await,
            "find_unused_imports" => self.tool_find_unused_imports(args).await,
            "find_large_widgets" => self.tool_find_large_widgets(args).await,
            "review_pr" => self.tool_review_pr(args).await,
            "review_function" => self.tool_review_function(args).await,
            "architecture_review" => self.tool_architecture_review(args).await,
            "flutter_review" => self.tool_flutter_review(args).await,
            "flutter_clean_arch_review" => self.tool_flutter_clean_arch_review(args).await,
            "flutter_bloc_review" => self.tool_flutter_bloc_review(args).await,
            "flutter_riverpod_review" => self.tool_flutter_riverpod_review(args).await,
            "react_review" => self.tool_react_review(args).await,
            "react_hooks_review" => self.tool_react_hooks_review(args).await,
            "react_clean_arch_review" => self.tool_react_clean_arch_review(args).await,
            "generate_refactor" => self.tool_generate_refactor(args).await,
            "explain_issue" => self.tool_explain_issue(args).await,
            "custom_rules_review" => self.tool_custom_rules_review(args).await,
            "design_system_review" => self.tool_design_system_review(args).await,
            "accessibility_review" => self.tool_accessibility_review(args).await,
            "ui_consistency_review" => self.tool_ui_consistency_review(args).await,
            "component_inventory" => self.tool_component_inventory(args).await,
            "i18n_review" => self.tool_i18n_review(args).await,
            "performance_review" => self.tool_performance_review(args).await,
            "responsive_review" => self.tool_responsive_review(args).await,
            "error_states_review" => self.tool_error_states_review(args).await,
            "navigation_review" => self.tool_navigation_review(args).await,
            "state_management_review" => self.tool_state_management_review(args).await,
            "security_ui_review" => self.tool_security_ui_review(args).await,
            "api_usage_review" => self.tool_api_usage_review(args).await,
            "test_gap_review" => self.tool_test_gap_review(args).await,
            "find_dead_code" => self.tool_find_dead_code(args).await,
            _ => Err(format!("Unknown tool: {name}")),
        }
    }

    async fn tool_scan_repository(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let config = ConfigLoader::load_from_dir(&path)
            .map_err(|e| e.to_string())?;
        let scanner = RepositoryScanner::from_config(&path, &config);
        let result = scanner.scan().map_err(|e| e.to_string())?;
        serde_json::to_value(&result).map_err(|e| e.to_string())
    }

    async fn tool_scan_file(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let path_str = path.to_string_lossy().to_string();

        let language = coderadar_core::Language::from_path(&path)
            .ok_or_else(|| format!("Unsupported file type: {}", path.display()))?;

        let content = std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;

        let mut engine = ParseEngine::new();
        let parsed = engine
            .parse_file(&path_str, language, &content)
            .map_err(|e| e.to_string())?;

        serde_json::to_value(&parsed).map_err(|e| e.to_string())
    }

    async fn tool_find_duplicates(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let min_lines = args
            .get("min_lines")
            .and_then(|v| v.as_u64())
            .unwrap_or(3) as u32;

        let config = ConfigLoader::load_from_dir(&path)
            .map_err(|e| e.to_string())?;
        let scanner = RepositoryScanner::from_config(&path, &config);
        let scan = scanner.scan().map_err(|e| e.to_string())?;

        let mut parser = ParseEngine::new();
        let parsed = parser.parse_scan_result(&scan);

        let detector = DuplicateDetector::with_options(
            coderadar_analyzers::duplicate::DuplicateOptions {
                min_lines,
                ..Default::default()
            },
        );
        let clusters = detector.find_duplicates(&parsed);
        let issues = detector.clusters_to_issues(&clusters);

        Ok(json!({
            "clusters": clusters,
            "issues": issues,
            "cluster_count": clusters.len(),
            "files_analyzed": parsed.len()
        }))
    }

    async fn tool_review_file(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let result = self.analyze_path(&path).await?;
        serde_json::to_value(&result.report).map_err(|e| e.to_string())
    }

    async fn tool_security_review(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let result = self.analyze_path(&path).await?;
        let security_issues: Vec<_> = result
            .issues
            .iter()
            .filter(|i| {
                i.rule_id.contains("security")
                    || format!("{:?}", i.category).contains("Security")
            })
            .collect();
        Ok(json!({
            "issues": security_issues,
            "count": security_issues.len()
        }))
    }

    async fn tool_complexity_review(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let result = self.analyze_path(&path).await?;
        let complexity_issues: Vec<_> = result
            .issues
            .iter()
            .filter(|i| i.rule_id.contains("complexity"))
            .collect();
        Ok(json!({
            "issues": complexity_issues,
            "count": complexity_issues.len()
        }))
    }

    async fn tool_generate_report(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let format_str = args
            .get("format")
            .and_then(|f| f.as_str())
            .unwrap_or("json");
        let format: ReportFormat = format_str
            .parse()
            .map_err(|e: String| e)?;

        let result = self.analyze_path(&path).await?;
        let report_text = ReportGenerator::generate(&result.report, format)
            .map_err(|e| e.to_string())?;

        Ok(json!({
            "format": format_str,
            "report": report_text,
            "issue_count": result.report.issues.len()
        }))
    }

    async fn tool_find_unused_imports(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let result = self.analyze_path(&path).await?;
        let mut unused = Vec::new();

        for file in &result.parsed_files {
            for import in &file.symbol_table.imports {
                let import_name = import
                    .path
                    .split('/')
                    .next_back()
                    .unwrap_or(&import.path)
                    .split('.')
                    .next()
                    .unwrap_or(&import.path);

                if !file.content.contains(import_name) {
                    unused.push(json!({
                        "file": file.path,
                        "import": import.path,
                        "location": import.location
                    }));
                }
            }
        }

        Ok(json!({ "unused_imports": unused, "count": unused.len() }))
    }

    async fn tool_find_large_widgets(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let max_lines = args
            .get("max_lines")
            .and_then(|v| v.as_u64())
            .unwrap_or(100) as u32;

        let result = self.analyze_path(&path).await?;
        let large_widgets: Vec<_> = result
            .parsed_files
            .iter()
            .flat_map(|f| f.extracted_units.iter())
            .filter(|u| {
                u.kind == coderadar_core::SymbolKind::Widget && u.line_count > max_lines
            })
            .collect();

        Ok(json!({
            "large_widgets": large_widgets,
            "count": large_widgets.len(),
            "threshold": max_lines
        }))
    }

    async fn tool_review_pr(&self, args: &Value) -> Result<Value, String> {
        let diff = args
            .get("diff")
            .and_then(|d| d.as_str())
            .map(|s| s.to_string());

        let diff = if let Some(d) = diff {
            d
        } else if let Some(path) = args.get("path").and_then(|p| p.as_str()) {
            std::fs::read_to_string(path)
                .map_err(|e| format!("Failed to read diff: {e}"))?
        } else {
            return Err("Either 'diff' or 'path' parameter is required".to_string());
        };

        let role = parse_role(args.get("role").and_then(|r| r.as_str()));
        let config = if let Some(path) = args.get("repo_path").and_then(|p| p.as_str()) {
            load_config_for_path(Path::new(path))
        } else {
            self.config.clone()
        };

        if !config.ai.enabled {
            return Ok(json!({
                "summary": format!("PR review of {} bytes of diff", diff.len()),
                "blocking_issues": [],
                "non_blocking_issues": [],
                "suggestions": [],
                "note": "AI is disabled. Set [ai] enabled = true in coderadar.toml and CODERADAR_API_KEY for Groq."
            }));
        }

        let engine = ai_engine(&config)?;
        let review = engine.review_pr(&diff, role).await.map_err(|e| e.to_string())?;
        Ok(review_result_json(&review))
    }

    async fn tool_review_function(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let path_str = path.to_string_lossy().to_string();
        let function_name = args
            .get("function_name")
            .and_then(|f| f.as_str())
            .ok_or("function_name is required")?;

        let language = coderadar_core::Language::from_path(&path)
            .ok_or_else(|| format!("Unsupported file: {}", path.display()))?;
        let content = std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())?;

        let mut engine = ParseEngine::new();
        let parsed = engine
            .parse_file(&path_str, language, &content)
            .map_err(|e| e.to_string())?;

        let function = parsed
            .extracted_units
            .iter()
            .find(|u| u.name == function_name)
            .ok_or_else(|| {
                format!(
                    "Function '{function_name}' not found in {}",
                    path.display()
                )
            })?;

        Ok(json!({
            "function": function,
            "issues": [],
            "summary": format!("Review of function '{function_name}'")
        }))
    }

    async fn tool_architecture_review(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let result = self
            .analyze_with_flags(
                &path,
                AnalyzerConfig {
                    duplicate: false,
                    dead_code: false,
                    security: false,
                    architecture: true,
                    complexity: false,
                    performance: false,
                    code_smells: false,
                    flutter: false,
                    react: false,
                    naming: false,
                },
            )
            .await?;

        let violations: Vec<_> = result
            .issues
            .iter()
            .filter(|i| i.category == coderadar_core::IssueCategory::Architecture)
            .collect();

        Ok(json!({
            "violations": violations,
            "count": violations.len(),
            "files_analyzed": result.parsed_files.len()
        }))
    }

    async fn tool_flutter_review(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let result = self
            .analyze_with_flags(
                &path,
                AnalyzerConfig {
                    duplicate: false,
                    dead_code: false,
                    security: false,
                    architecture: true,
                    complexity: false,
                    performance: false,
                    code_smells: false,
                    flutter: true,
                    react: false,
                    naming: false,
                },
            )
            .await?;

        let issues: Vec<_> = result
            .issues
            .iter()
            .filter(|i| i.category == coderadar_core::IssueCategory::Flutter)
            .collect();

        Ok(json!({
            "issues": issues,
            "dart_files": result.parsed_files.iter().filter(|f| f.language == coderadar_core::Language::Dart).count(),
            "count": issues.len()
        }))
    }

    async fn tool_flutter_clean_arch_review(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let result = self.analyze_path(&path).await?;
        let issues: Vec<_> = ArchitectureAnalyzer
            .analyze(&result.parsed_files)
            .into_iter()
            .filter(|i| !i.rule_id.contains("react"))
            .collect();
        Ok(json!({ "issues": issues, "count": issues.len() }))
    }

    async fn tool_flutter_bloc_review(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let result = self.analyze_path(&path).await?;
        let issues = BlocAnalyzer.analyze(&result.parsed_files);
        Ok(json!({ "issues": issues, "count": issues.len() }))
    }

    async fn tool_flutter_riverpod_review(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let result = self.analyze_path(&path).await?;
        let issues = RiverpodAnalyzer.analyze(&result.parsed_files);
        Ok(json!({ "issues": issues, "count": issues.len() }))
    }

    async fn tool_react_review(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let result = self
            .analyze_with_flags(
                &path,
                AnalyzerConfig {
                    duplicate: false,
                    dead_code: false,
                    security: false,
                    architecture: true,
                    complexity: false,
                    performance: false,
                    code_smells: false,
                    flutter: false,
                    react: true,
                    naming: false,
                },
            )
            .await?;

        let issues: Vec<_> = result
            .issues
            .iter()
            .filter(|i| i.category == coderadar_core::IssueCategory::React)
            .collect();

        Ok(json!({ "issues": issues, "count": issues.len() }))
    }

    async fn tool_react_hooks_review(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let result = self.analyze_path(&path).await?;
        let issues = ReactAnalyzer.analyze_hooks(&result.parsed_files);
        Ok(json!({ "issues": issues, "count": issues.len() }))
    }

    async fn tool_react_clean_arch_review(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let result = self.analyze_path(&path).await?;
        let issues = ReactAnalyzer.analyze_clean_arch(&result.parsed_files);
        Ok(json!({ "issues": issues, "count": issues.len() }))
    }

    async fn tool_generate_refactor(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let goal = args
            .get("goal")
            .and_then(|g| g.as_str())
            .ok_or("goal is required")?;

        let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let language = coderadar_core::Language::from_path(&path)
            .map(|l| format!("{l:?}"))
            .unwrap_or_else(|| "unknown".to_string());

        let config = load_config_for_path(&path);
        if !config.ai.enabled {
            return Ok(json!({
                "path": path.to_string_lossy(),
                "goal": goal,
                "suggestion": format!("Consider refactoring to achieve: {goal}"),
                "note": "AI is disabled. Set [ai] enabled = true in coderadar.toml and CODERADAR_API_KEY for Groq."
            }));
        }

        let engine = ai_engine(&config)?;
        let suggestion = engine
            .generate_refactor(&content, &language, goal)
            .await
            .map_err(|e| e.to_string())?;

        Ok(json!({
            "path": path.to_string_lossy(),
            "goal": goal,
            "suggestion": suggestion
        }))
    }

    async fn tool_explain_issue(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let rule_id = args
            .get("rule_id")
            .and_then(|r| r.as_str())
            .ok_or("rule_id is required")?;
        let line = args.get("line").and_then(|l| l.as_u64());

        let config = load_config_for_path(&path);
        let result = self.analyze_path(&path).await?;
        let issue = find_issue_in_result(&result.issues, rule_id, line)
            .ok_or_else(|| format!("Issue with rule '{rule_id}' not found"))?;

        let content = std::fs::read_to_string(&path).unwrap_or_default();

        if !config.ai.enabled {
            return Ok(json!({
                "issue": issue,
                "explanation": format!(
                    "{}: {}. {}",
                    issue.title,
                    issue.message,
                    issue.suggestion.as_deref().unwrap_or("No suggestion available.")
                ),
                "note": "AI is disabled. Set [ai] enabled = true in coderadar.toml and CODERADAR_API_KEY for Groq."
            }));
        }

        let engine = ai_engine(&config)?;
        let explanation = engine
            .explain_issue(issue, &content)
            .await
            .map_err(|e| e.to_string())?;

        Ok(json!({
            "issue": issue,
            "explanation": explanation
        }))
    }

    async fn tool_custom_rules_review(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let config = load_config_for_path(&path);
        let engine = ai_engine(&config)?;
        let files = load_parsed_for_path(&path, &config).await?;
        let result = engine
            .custom_rules_review(repo_root(&path), &files)
            .await
            .map_err(|e| e.to_string())?;
        Ok(task_result_json(&result))
    }

    async fn tool_design_system_review(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let hints = args.get("hints").and_then(|h| h.as_str());
        let config = load_config_for_path(&path);
        let engine = ai_engine(&config)?;
        let files = load_parsed_for_path(&path, &config).await?;
        let result = engine
            .design_system_review(&files, hints)
            .await
            .map_err(|e| e.to_string())?;
        Ok(task_result_json(&result))
    }

    async fn tool_accessibility_review(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let config = load_config_for_path(&path);
        let engine = ai_engine(&config)?;
        let files = load_parsed_for_path(&path, &config).await?;
        let result = engine
            .accessibility_review(&files)
            .await
            .map_err(|e| e.to_string())?;
        Ok(task_result_json(&result))
    }

    async fn tool_ui_consistency_review(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let config = load_config_for_path(&path);
        let engine = ai_engine(&config)?;
        let files = load_parsed_for_path(&path, &config).await?;
        let result = engine
            .ui_consistency_review(&files)
            .await
            .map_err(|e| e.to_string())?;
        Ok(task_result_json(&result))
    }

    async fn tool_component_inventory(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let config = load_config_for_path(&path);
        let engine = ai_engine(&config)?;
        let files = load_parsed_for_path(&path, &config).await?;
        let result = engine
            .component_inventory(&files)
            .await
            .map_err(|e| e.to_string())?;
        Ok(task_result_json(&result))
    }

    async fn tool_i18n_review(&self, args: &Value) -> Result<Value, String> {
        self.run_ai_task_kind(args, AiTaskKind::I18n).await
    }

    async fn tool_performance_review(&self, args: &Value) -> Result<Value, String> {
        self.run_ai_task_kind(args, AiTaskKind::Performance).await
    }

    async fn tool_responsive_review(&self, args: &Value) -> Result<Value, String> {
        self.run_ai_task_kind(args, AiTaskKind::Responsive).await
    }

    async fn tool_error_states_review(&self, args: &Value) -> Result<Value, String> {
        self.run_ai_task_kind(args, AiTaskKind::ErrorStates).await
    }

    async fn tool_navigation_review(&self, args: &Value) -> Result<Value, String> {
        self.run_ai_task_kind(args, AiTaskKind::Navigation).await
    }

    async fn tool_state_management_review(&self, args: &Value) -> Result<Value, String> {
        self.run_ai_task_kind(args, AiTaskKind::StateManagement).await
    }

    async fn tool_security_ui_review(&self, args: &Value) -> Result<Value, String> {
        self.run_ai_task_kind(args, AiTaskKind::SecurityUi).await
    }

    async fn tool_api_usage_review(&self, args: &Value) -> Result<Value, String> {
        self.run_ai_task_kind(args, AiTaskKind::ApiUsage).await
    }

    async fn tool_test_gap_review(&self, args: &Value) -> Result<Value, String> {
        self.run_ai_task_kind(args, AiTaskKind::TestGaps).await
    }

    async fn run_ai_task_kind(&self, args: &Value, kind: AiTaskKind) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let config = load_config_for_path(&path);
        let engine = ai_engine(&config)?;
        let files = load_parsed_for_path(&path, &config).await?;
        let result = match kind {
            AiTaskKind::I18n => engine.i18n_review(&files).await,
            AiTaskKind::Performance => engine.performance_review(&files).await,
            AiTaskKind::Responsive => engine.responsive_review(&files).await,
            AiTaskKind::ErrorStates => engine.error_states_review(&files).await,
            AiTaskKind::Navigation => engine.navigation_review(&files).await,
            AiTaskKind::StateManagement => engine.state_management_review(&files).await,
            AiTaskKind::SecurityUi => engine.security_ui_review(&files).await,
            AiTaskKind::ApiUsage => engine.api_usage_review(&files).await,
            AiTaskKind::TestGaps => engine.test_gap_review(&files).await,
        }
        .map_err(|e| e.to_string())?;
        Ok(task_result_json(&result))
    }

    async fn tool_find_dead_code(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let result = self.analyze_path(&path).await?;

        let mut dead_code = Vec::new();
        for file in &result.parsed_files {
            for symbol in &file.symbol_table.symbols {
                if matches!(
                    symbol.kind,
                    coderadar_core::SymbolKind::Function | coderadar_core::SymbolKind::Method
                ) {
                    let is_called = file
                        .call_graph
                        .edges
                        .values()
                        .any(|callees| callees.contains(&symbol.name));

                    let is_entry = symbol.name == "main"
                        || symbol.modifiers.contains(&"pub".to_string())
                        || symbol.name.starts_with("test_");

                    if !is_called && !is_entry {
                        dead_code.push(json!({
                            "name": symbol.name,
                            "file": file.path,
                            "kind": format!("{:?}", symbol.kind),
                            "location": symbol.location
                        }));
                    }
                }
            }
        }

        Ok(json!({
            "dead_code": dead_code,
            "count": dead_code.len()
        }))
    }

    async fn analyze_with_flags(
        &self,
        path: &Path,
        analyzers: AnalyzerConfig,
    ) -> Result<coderadar_core::AnalysisResult, String> {
        if path.is_file() {
            return self.analyze_single_file(path).await;
        }

        let mut config = ConfigLoader::load_from_dir(path).map_err(|e| e.to_string())?;
        config.analyzers = analyzers;
        let scanner = RepositoryScanner::from_config(path, &config);
        let scan = scanner.scan().map_err(|e| e.to_string())?;

        let mut parser = ParseEngine::new();
        let parsed = parser.parse_scan_result(&scan);

        let engine = AnalysisEngine::with_options(AnalysisOptions {
            analyzers: config.analyzers.clone(),
        });
        Ok(engine.analyze(&scan, &parsed))
    }

    async fn analyze_path(
        &self,
        path: &Path,
    ) -> Result<coderadar_core::AnalysisResult, String> {
        if path.is_file() {
            return self.analyze_single_file(path).await;
        }

        let config = ConfigLoader::load_from_dir(path)
            .map_err(|e| e.to_string())?;
        let scanner = RepositoryScanner::from_config(path, &config);
        let scan = scanner.scan().map_err(|e| e.to_string())?;

        let mut parser = ParseEngine::new();
        let parsed = parser.parse_scan_result(&scan);

        let engine = AnalysisEngine::with_options(AnalysisOptions {
            analyzers: config.analyzers.clone(),
        });
        Ok(engine.analyze(&scan, &parsed))
    }

    async fn analyze_single_file(
        &self,
        path: &Path,
    ) -> Result<coderadar_core::AnalysisResult, String> {
        let path_str = path.to_string_lossy().to_string();
        let language = coderadar_core::Language::from_path(path)
            .ok_or_else(|| format!("Unsupported file: {}", path.display()))?;

        let content = std::fs::read_to_string(path)
            .map_err(|e| e.to_string())?;

        let mut parse_engine = ParseEngine::new();
        let parsed = parse_engine
            .parse_file(&path_str, language, &content)
            .map_err(|e| e.to_string())?;

        let scan = coderadar_core::ScanResult {
            root: path.parent().unwrap_or(path).to_path_buf(),
            files: vec![coderadar_core::ScannedFile {
                path: path.to_path_buf(),
                relative_path: path_str.clone(),
                language: Some(language),
                content_hash: parsed.content_hash.clone(),
                line_count: parsed.line_count,
                byte_size: parsed.byte_size as u64,
                is_test: false,
                is_generated: false,
            }],
            total_files: 1,
            total_lines: u64::from(parsed.line_count),
            total_bytes: parsed.byte_size as u64,
            duration_ms: 0,
            skipped_files: 0,
        };

        let engine = AnalysisEngine::new();
        Ok(engine.analyze(&scan, &[parsed]))
    }

    /// Run the MCP server on stdio (blocking).
    pub async fn run_stdio(&mut self) -> anyhow::Result<()> {
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

        let stdin = tokio::io::stdin();
        let mut reader = BufReader::new(stdin);
        let mut stdout = tokio::io::stdout();
        let mut line = String::new();

        info!("CodeRadar MCP server started on stdio");

        loop {
            line.clear();
            let bytes_read = reader.read_line(&mut line).await?;
            if bytes_read == 0 {
                break;
            }

            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            let request: JsonRpcRequest = match serde_json::from_str(trimmed) {
                Ok(req) => req,
                Err(e) => {
                    let error_response = JsonRpcResponse::error(
                        None,
                        error_codes::PARSE_ERROR,
                        format!("Parse error: {e}"),
                    );
                    let response_json = serde_json::to_string(&error_response)?;
                    stdout.write_all(response_json.as_bytes()).await?;
                    stdout.write_all(b"\n").await?;
                    stdout.flush().await?;
                    continue;
                }
            };

            // Notifications (no id) don't get responses
            if request.id.is_none()
                && (request.method.starts_with("notifications/")
                    || request.method == "initialized")
            {
                if request.method == "initialized"
                    || request.method == "notifications/initialized"
                {
                    self.initialized = true;
                }
                continue;
            }

            let response = self.handle_request(request).await;
            let response_json = serde_json::to_string(&response)?;
            stdout.write_all(response_json.as_bytes()).await?;
            stdout.write_all(b"\n").await?;
            stdout.flush().await?;
        }

        Ok(())
    }
}

enum AiTaskKind {
    I18n,
    Performance,
    Responsive,
    ErrorStates,
    Navigation,
    StateManagement,
    SecurityUi,
    ApiUsage,
    TestGaps,
}

fn get_path_arg(args: &Value) -> Result<PathBuf, String> {
    args.get("path")
        .and_then(|p| p.as_str())
        .map(PathBuf::from)
        .ok_or_else(|| "Missing required parameter: path".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::JsonRpcRequest;

    #[tokio::test]
    async fn handles_initialize() {
        let mut server = McpServer::with_default_config();
        let request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: Some(json!(1)),
            method: "initialize".to_string(),
            params: json!({
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": {},
                "clientInfo": { "name": "test", "version": "1.0" }
            }),
        };

        let response = server.handle_request(request).await;
        assert!(response.result.is_some());
        assert!(response.error.is_none());
    }

    #[tokio::test]
    async fn lists_tools() {
        let server = McpServer::with_default_config();
        let request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: Some(json!(2)),
            method: "tools/list".to_string(),
            params: json!({}),
        };

        let mut server = server;
        let response = server.handle_request(request).await;
        let result = response.result.unwrap();
        let tools = result.get("tools").unwrap().as_array().unwrap();
        assert!(tools.len() >= 36);
    }
}
