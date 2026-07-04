use crate::protocol::{
    error_codes, JsonRpcRequest, JsonRpcResponse, ServerCapabilities, ServerInfo, ToolsCapability,
    PROTOCOL_VERSION,
};
use crate::tools::list_tools;
use coderadar_ai::{review_pr, ReviewRole};
use coderadar_analyzers::{AnalysisEngine, AnalysisOptions, DuplicateDetector};
use coderadar_config::{AnalyzerConfig, CodeRadarConfig, ConfigLoader};
use coderadar_parser::ParseEngine;
use coderadar_reports::{ReportFormat, ReportGenerator};
use coderadar_scanner::RepositoryScanner;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use tracing::{error, info};

/// MCP server handling JSON-RPC over stdio.
pub struct McpServer {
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
        let tool_name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
        let arguments = params.get("arguments").cloned().unwrap_or(json!({}));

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
            "generate_refactor" => self.tool_generate_refactor(args).await,
            "explain_issue" => self.tool_explain_issue(args).await,
            "find_dead_code" => self.tool_find_dead_code(args).await,
            _ => Err(format!("Unknown tool: {name}")),
        }
    }

    async fn tool_scan_repository(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let config = ConfigLoader::load_from_dir(&path).map_err(|e| e.to_string())?;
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
        let min_lines = args.get("min_lines").and_then(|v| v.as_u64()).unwrap_or(3) as u32;

        let config = ConfigLoader::load_from_dir(&path).map_err(|e| e.to_string())?;
        let scanner = RepositoryScanner::from_config(&path, &config);
        let scan = scanner.scan().map_err(|e| e.to_string())?;

        let mut parser = ParseEngine::new();
        let parsed = parser.parse_scan_result(&scan);

        let detector =
            DuplicateDetector::with_options(coderadar_analyzers::duplicate::DuplicateOptions {
                min_lines,
                ..Default::default()
            });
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
                i.rule_id.contains("security") || format!("{:?}", i.category).contains("Security")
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
        let format: ReportFormat = format_str.parse().map_err(|e: String| e)?;

        let result = self.analyze_path(&path).await?;
        let report_text =
            ReportGenerator::generate(&result.report, format).map_err(|e| e.to_string())?;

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
            .filter(|u| u.kind == coderadar_core::SymbolKind::Widget && u.line_count > max_lines)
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
            std::fs::read_to_string(path).map_err(|e| format!("Failed to read diff: {e}"))?
        } else {
            return Err("Either 'diff' or 'path' parameter is required".to_string());
        };

        let role = parse_review_role(args.get("role").and_then(|r| r.as_str()));
        let file_path = args.get("path").and_then(|p| p.as_str());

        let result = review_pr(&self.config, &diff, role, file_path)
            .await
            .map_err(|e| e.to_string())?;

        Ok(json!({
            "summary": result.summary,
            "confidence": result.confidence,
            "blocking_issues": result.blocking_issues,
            "non_blocking_issues": result.non_blocking_issues,
            "suggestions": result.suggestions,
            "role": format!("{:?}", role),
        }))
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
        let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;

        let mut engine = ParseEngine::new();
        let parsed = engine
            .parse_file(&path_str, language, &content)
            .map_err(|e| e.to_string())?;

        let function = parsed
            .extracted_units
            .iter()
            .find(|u| u.name == function_name)
            .ok_or_else(|| format!("Function '{function_name}' not found in {}", path.display()))?;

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
                    architecture: false,
                    complexity: false,
                    performance: false,
                    code_smells: false,
                    flutter: true,
                    naming: false,
                },
            )
            .await?;

        let flutter_issues: Vec<_> = result
            .issues
            .iter()
            .filter(|i| i.category == coderadar_core::IssueCategory::Flutter)
            .collect();

        let dart_files = result
            .parsed_files
            .iter()
            .filter(|f| f.language == coderadar_core::Language::Dart)
            .count();

        Ok(json!({
            "issues": flutter_issues,
            "dart_files": dart_files,
            "count": flutter_issues.len()
        }))
    }

    async fn tool_generate_refactor(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let goal = args
            .get("goal")
            .and_then(|g| g.as_str())
            .ok_or("goal is required")?;

        let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let language = coderadar_core::Language::from_path(&path)
            .map(|l| l.as_str())
            .unwrap_or("unknown");

        if self.config.ai.enabled {
            let registry = coderadar_ai::AiProviderRegistry::from_config(&self.config.ai)
                .map_err(|e| e.to_string())?;
            if let Some(provider) = registry.default_provider(&self.config.ai) {
                let suggestion = provider
                    .generate_refactor(&content, language, goal)
                    .await
                    .map_err(|e| e.to_string())?;
                return Ok(json!({
                    "path": path.to_string_lossy(),
                    "goal": goal,
                    "suggestion": suggestion,
                }));
            }
        }

        Ok(json!({
            "path": path.to_string_lossy(),
            "goal": goal,
            "suggestion": format!(
                "Consider refactoring '{}' to achieve: {goal}",
                path.display()
            ),
            "note": "Enable [ai] in coderadar.toml for automated refactoring"
        }))
    }

    async fn tool_explain_issue(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let rule_id = args
            .get("rule_id")
            .and_then(|r| r.as_str())
            .ok_or("rule_id is required")?;

        let result = self.analyze_path(&path).await?;
        let issue = result
            .issues
            .iter()
            .find(|i| i.rule_id == rule_id)
            .ok_or_else(|| format!("Issue with rule '{rule_id}' not found"))?;

        let mut explanation = format!(
            "{}: {}. {}",
            issue.title,
            issue.message,
            issue
                .suggestion
                .as_deref()
                .unwrap_or("No suggestion available.")
        );

        if self.config.ai.enabled {
            let registry = coderadar_ai::AiProviderRegistry::from_config(&self.config.ai)
                .map_err(|e| e.to_string())?;
            if let Some(provider) = registry.default_provider(&self.config.ai) {
                if let Ok(content) = std::fs::read_to_string(&path) {
                    if let Ok(ai_explanation) = provider.explain_issue(issue, &content).await {
                        explanation = ai_explanation;
                    }
                }
            }
        }

        Ok(json!({
            "issue": issue,
            "explanation": explanation,
        }))
    }

    async fn tool_find_dead_code(&self, args: &Value) -> Result<Value, String> {
        let path = get_path_arg(args)?;
        let result = self.analyze_path(&path).await?;

        let dead_issues: Vec<_> = result
            .issues
            .iter()
            .filter(|i| {
                i.category == coderadar_core::IssueCategory::DeadCode
                    || i.category == coderadar_core::IssueCategory::UnusedImport
            })
            .collect();

        let reachability = coderadar_analyzers::DeadCodeAnalyzer::new()
            .compute_reachability_for_files(&result.parsed_files);

        Ok(json!({
            "issues": dead_issues,
            "count": dead_issues.len(),
            "reachability": {
                "entry_points": reachability.entry_points,
                "reachable_count": reachability.reachable.len(),
                "total_symbols": reachability.total_symbols,
            }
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

        let mut engine = AnalysisEngine::with_options(AnalysisOptions {
            analyzers: config.analyzers.clone(),
            embedding: config.embedding.clone(),
        });
        Ok(engine.analyze(&scan, &parsed))
    }

    async fn analyze_path(&self, path: &Path) -> Result<coderadar_core::AnalysisResult, String> {
        if path.is_file() {
            return self.analyze_single_file(path).await;
        }

        let config = ConfigLoader::load_from_dir(path).map_err(|e| e.to_string())?;
        let scanner = RepositoryScanner::from_config(path, &config);
        let scan = scanner.scan().map_err(|e| e.to_string())?;

        let mut parser = ParseEngine::new();
        let parsed = parser.parse_scan_result(&scan);

        let mut engine = AnalysisEngine::with_options(AnalysisOptions {
            analyzers: config.analyzers.clone(),
            embedding: config.embedding.clone(),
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

        let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;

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

        let mut engine = AnalysisEngine::new();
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
                && (request.method.starts_with("notifications/") || request.method == "initialized")
            {
                if request.method == "initialized" || request.method == "notifications/initialized"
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

fn parse_review_role(role: Option<&str>) -> ReviewRole {
    match role.unwrap_or("principal_engineer") {
        "staff_flutter_engineer" => ReviewRole::StaffFlutterEngineer,
        "compiler_engineer" => ReviewRole::CompilerEngineer,
        "security_engineer" => ReviewRole::SecurityEngineer,
        "architecture_reviewer" => ReviewRole::ArchitectureReviewer,
        _ => ReviewRole::PrincipalEngineer,
    }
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
        assert!(tools.len() >= 15);
    }
}
