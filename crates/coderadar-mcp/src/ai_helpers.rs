use coderadar_ai::{AiEngine, AiTaskResult, ReviewRole};
use coderadar_config::{ConfigLoader, CodeRadarConfig};
use coderadar_core::{Issue, ParsedFile, ReviewResult};
use coderadar_parser::ParseEngine;
use coderadar_scanner::RepositoryScanner;
use serde_json::{json, Value};
use std::path::Path;

pub async fn load_parsed_for_path(
    path: &Path,
    config: &CodeRadarConfig,
) -> Result<Vec<ParsedFile>, String> {
    if path.is_file() {
        let language = coderadar_core::Language::from_path(path)
            .ok_or_else(|| format!("Unsupported file: {}", path.display()))?;
        let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let mut parser = ParseEngine::new();
        let parsed = parser
            .parse_file(&path.to_string_lossy(), language, &content)
            .map_err(|e| e.to_string())?;
        return Ok(vec![parsed]);
    }

    let mut cfg = config.clone();
    cfg.analyzers.flutter = true;
    cfg.analyzers.react = true;

    let scanner = RepositoryScanner::from_config(path, &cfg);
    let scan = scanner.scan().map_err(|e| e.to_string())?;
    let mut parser = ParseEngine::new();
    Ok(parser.parse_scan_result(&scan))
}

pub fn load_config_for_path(path: &Path) -> CodeRadarConfig {
    let root = if path.is_file() {
        path.parent().unwrap_or(path)
    } else {
        path
    };
    ConfigLoader::load_from_dir(root).unwrap_or_default()
}

pub fn ai_engine(config: &CodeRadarConfig) -> Result<AiEngine, String> {
    AiEngine::try_new(config).map_err(|e| e.to_string())
}

pub fn task_result_json(result: &AiTaskResult) -> Value {
    json!({
        "summary": result.summary,
        "confidence": result.confidence,
        "detected_design_system": result.detected_design_system,
        "theme_tokens": result.theme_tokens,
        "issues": result.issues,
        "count": result.issues.len(),
        "files_reviewed": result.files_reviewed,
        "rules_path": result.rules_path,
    })
}

pub fn review_result_json(review: &ReviewResult) -> Value {
    json!({
        "summary": review.summary,
        "confidence": review.confidence,
        "blocking_issues": review.blocking_issues,
        "non_blocking_issues": review.non_blocking_issues,
        "suggestions": review.suggestions,
    })
}

pub fn parse_role(value: Option<&str>) -> ReviewRole {
    match value.unwrap_or("principal").to_lowercase().as_str() {
        "flutter" | "staff_flutter_engineer" => ReviewRole::StaffFlutterEngineer,
        "security" | "security_engineer" => ReviewRole::SecurityEngineer,
        "architecture" | "architecture_reviewer" => ReviewRole::ArchitectureReviewer,
        "compiler" | "compiler_engineer" => ReviewRole::CompilerEngineer,
        _ => ReviewRole::PrincipalEngineer,
    }
}

pub fn repo_root(path: &Path) -> &Path {
    if path.is_file() {
        path.parent().unwrap_or(path)
    } else {
        path
    }
}

pub fn ai_disabled_note() -> Value {
    json!({
        "note": "AI is disabled. Set [ai] enabled = true in coderadar.toml and CODERADAR_API_KEY for Groq."
    })
}

pub fn find_issue_in_result<'a>(
    issues: &'a [Issue],
    rule_id: &str,
    line: Option<u64>,
) -> Option<&'a Issue> {
    issues.iter().find(|i| {
        i.rule_id == rule_id && line.map_or(true, |l| i.location.range.start.line == l as u32)
    })
}
