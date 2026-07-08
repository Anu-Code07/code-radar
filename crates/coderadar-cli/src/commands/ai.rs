use coderadar_ai::{AiEngine, ReviewRole};
use coderadar_config::CodeRadarConfig;
use coderadar_parser::ParseEngine;
use coderadar_scanner::RepositoryScanner;
use std::path::{Path, PathBuf};

pub async fn run_ai_command(
    action: AiAction,
    path: &Path,
    config: &CodeRadarConfig,
) -> anyhow::Result<()> {
    let engine = AiEngine::try_new(config)
        .map_err(|e| anyhow::anyhow!("{e}"))?;

    if let Some(provider) = engine.provider_name() {
        println!("AI provider: {provider}");
    }

    match action {
        AiAction::Rules => {
            let result = engine.custom_rules_review(repo_root(path), &load_parsed_files(path, config).await?).await?;
            print_ai_result("Custom Rules Review", &result);
        }
        AiAction::DesignSystem { hints } => {
            let result = engine
                .design_system_review(&load_parsed_files(path, config).await?, hints.as_deref())
                .await?;
            print_ai_result("Design System Review", &result);
            if let Some(ds) = &result.detected_design_system {
                println!("\nDetected design system: {ds}");
            }
            if !result.theme_tokens.is_empty() {
                println!("Theme tokens: {}", result.theme_tokens.join(", "));
            }
        }
        AiAction::Accessibility => {
            let result = engine.accessibility_review(&load_parsed_files(path, config).await?).await?;
            print_ai_result("Accessibility Review", &result);
        }
        AiAction::Consistency => {
            let result = engine.ui_consistency_review(&load_parsed_files(path, config).await?).await?;
            print_ai_result("UI Consistency Review", &result);
        }
        AiAction::Components => {
            let result = engine.component_inventory(&load_parsed_files(path, config).await?).await?;
            print_ai_result("Component Inventory", &result);
        }
        AiAction::ReviewPr { diff_path, role } => {
            let diff = std::fs::read_to_string(&diff_path)?;
            let review = engine.review_pr(&diff, role).await?;
            print_pr_review(&review);
        }
        AiAction::I18n => {
            let result = engine.i18n_review(&load_parsed_files(path, config).await?).await?;
            print_ai_result("i18n / Localization Review", &result);
        }
        AiAction::Performance => {
            let result = engine.performance_review(&load_parsed_files(path, config).await?).await?;
            print_ai_result("UI Performance Review", &result);
        }
        AiAction::Responsive => {
            let result = engine.responsive_review(&load_parsed_files(path, config).await?).await?;
            print_ai_result("Responsive Layout Review", &result);
        }
        AiAction::ErrorStates => {
            let result = engine.error_states_review(&load_parsed_files(path, config).await?).await?;
            print_ai_result("Error / Loading / Empty States Review", &result);
        }
        AiAction::Navigation => {
            let result = engine.navigation_review(&load_parsed_files(path, config).await?).await?;
            print_ai_result("Navigation Review", &result);
        }
        AiAction::StateManagement => {
            let result = engine.state_management_review(&load_parsed_files(path, config).await?).await?;
            print_ai_result("State Management Review", &result);
        }
        AiAction::SecurityUi => {
            let result = engine.security_ui_review(&load_parsed_files(path, config).await?).await?;
            print_ai_result("UI Security Review", &result);
        }
        AiAction::ApiUsage => {
            let result = engine.api_usage_review(&load_parsed_files(path, config).await?).await?;
            print_ai_result("API Usage Review", &result);
        }
        AiAction::TestGaps => {
            let result = engine.test_gap_review(&load_parsed_files(path, config).await?).await?;
            print_ai_result("Test Gap Analysis", &result);
        }
    }

    Ok(())
}

#[derive(Debug, Clone)]
pub enum AiAction {
    Rules,
    DesignSystem { hints: Option<String> },
    Accessibility,
    Consistency,
    Components,
    ReviewPr { diff_path: PathBuf, role: ReviewRole },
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

fn repo_root(path: &Path) -> &Path {
    if path.is_file() {
        path.parent().unwrap_or(path)
    } else {
        path
    }
}

async fn load_parsed_files(
    path: &Path,
    config: &CodeRadarConfig,
) -> anyhow::Result<Vec<coderadar_core::ParsedFile>> {
    if path.is_file() {
        let language = coderadar_core::Language::from_path(path)
            .ok_or_else(|| anyhow::anyhow!("Unsupported file: {}", path.display()))?;
        let content = std::fs::read_to_string(path)?;
        let mut parser = ParseEngine::new();
        let parsed = parser.parse_file(&path.to_string_lossy(), language, &content)?;
        return Ok(vec![parsed]);
    }

    let root = path;
    let mut cfg = config.clone();
    cfg.analyzers.flutter = true;
    cfg.analyzers.react = true;

    let scanner = RepositoryScanner::from_config(root, &cfg);
    let scan = scanner.scan()?;
    let mut parser = ParseEngine::new();
    Ok(parser.parse_scan_result(&scan))
}

fn print_ai_result(title: &str, result: &coderadar_ai::AiTaskResult) {
    println!("{title}");
    println!("{}", "=".repeat(title.len()));
    println!("Files reviewed: {}", result.files_reviewed);
    if let Some(path) = &result.rules_path {
        println!("Rules file: {path}");
    }
    println!("Summary: {}", result.summary);
    println!("Confidence: {:.0}%", result.confidence * 100.0);
    println!();

    if result.issues.is_empty() {
        println!("No violations found.");
        return;
    }

    for issue in &result.issues {
        println!(
            "  [{}] {} — {} ({})",
            issue.severity, issue.title, issue.message, issue.location.file_path
        );
        if let Some(s) = &issue.suggestion {
            if !s.is_empty() {
                println!("         Fix: {s}");
            }
        }
    }
    println!("\nTotal: {} issue(s)", result.issues.len());
}

fn print_pr_review(review: &coderadar_core::ReviewResult) {
    print_pr_review_public(review);
}

pub fn print_pr_review_public(review: &coderadar_core::ReviewResult) {
    println!("PR Review");
    println!("=========");
    println!("{}", review.summary);
    println!();

    for (label, issues) in [
        ("Blocking", &review.blocking_issues),
        ("Non-blocking", &review.non_blocking_issues),
        ("Suggestions", &review.suggestions),
    ] {
        if issues.is_empty() {
            continue;
        }
        println!("{label}:");
        for issue in issues {
            println!("  [{}] {} — {}", issue.severity, issue.title, issue.message);
        }
        println!();
    }
}

pub fn parse_review_role(value: &str) -> ReviewRole {
    match value.to_lowercase().as_str() {
        "flutter" | "staff_flutter_engineer" => ReviewRole::StaffFlutterEngineer,
        "security" | "security_engineer" => ReviewRole::SecurityEngineer,
        "architecture" | "architecture_reviewer" => ReviewRole::ArchitectureReviewer,
        "compiler" | "compiler_engineer" => ReviewRole::CompilerEngineer,
        _ => ReviewRole::PrincipalEngineer,
    }
}
