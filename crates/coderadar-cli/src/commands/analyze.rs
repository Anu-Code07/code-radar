use coderadar_analyzers::{AnalysisEngine, AnalysisOptions};
use coderadar_config::CodeRadarConfig;
use coderadar_parser::ParseEngine;
use coderadar_scanner::RepositoryScanner;
use std::path::Path;

pub async fn run_full_analysis(
    path: &Path,
    config: &CodeRadarConfig,
) -> anyhow::Result<coderadar_core::AnalysisResult> {
    let scanner = RepositoryScanner::from_config(path, config);
    let scan = scanner.scan()?;

    let mut parser = ParseEngine::new();
    let parsed = parser.parse_scan_result(&scan);

    let engine = AnalysisEngine::with_options(AnalysisOptions {
        analyzers: config.analyzers.clone(),
    });

    Ok(engine.analyze(&scan, &parsed))
}

pub async fn run_duplicate(path: &Path, config: &CodeRadarConfig) -> anyhow::Result<()> {
    let result = run_full_analysis(path, config).await?;

    let dup_issues: Vec<_> = result
        .issues
        .iter()
        .filter(|i| i.rule_id.contains("duplicate"))
        .collect();

    println!("Duplicate Code Detection");
    println!("========================");
    println!("Files analyzed: {}", result.parsed_files.len());
    println!("Duplicates found: {}", dup_issues.len());
    println!();

    for (idx, issue) in dup_issues.iter().enumerate() {
        println!(
            "{}. [{}] {}",
            idx + 1,
            issue.severity,
            issue.title
        );
        println!("   {}", issue.location.file_path);
        println!("   {}", issue.message);
        if !issue.related_locations.is_empty() {
            println!("   Also in:");
            for loc in &issue.related_locations {
                println!("     - {}", loc.file_path);
            }
        }
        println!();
    }

    Ok(())
}

pub async fn run_security(path: &Path, config: &CodeRadarConfig) -> anyhow::Result<()> {
    let mut config = config.clone();
    config.analyzers = coderadar_config::AnalyzerConfig {
        duplicate: false,
        dead_code: false,
        security: true,
        architecture: false,
        complexity: false,
        performance: false,
        code_smells: false,
        flutter: false,
        naming: false,
    };

    let result = run_full_analysis(path, &config).await?;
    print_issues("Security Scan", &result.issues);
    Ok(())
}

pub async fn run_complexity(path: &Path, config: &CodeRadarConfig) -> anyhow::Result<()> {
    let mut config = config.clone();
    config.analyzers = coderadar_config::AnalyzerConfig {
        duplicate: false,
        dead_code: false,
        security: false,
        architecture: false,
        complexity: true,
        performance: false,
        code_smells: false,
        flutter: false,
        naming: false,
    };

    let result = run_full_analysis(path, &config).await?;
    print_issues("Complexity Analysis", &result.issues);
    Ok(())
}

pub async fn run_architecture(path: &Path, config: &CodeRadarConfig) -> anyhow::Result<()> {
    let result = run_full_analysis(path, config).await?;

    println!("Architecture Analysis");
    println!("=====================");
    println!("Files analyzed: {}", result.parsed_files.len());

    let mut violations = 0;
    for file in &result.parsed_files {
        for import in &file.symbol_table.imports {
            let import_lower = import.path.to_lowercase();
            let file_lower = file.path.to_lowercase();

            if file_lower.contains("presentation") && import_lower.contains("data") {
                violations += 1;
                println!(
                    "  [HIGH] Presentation importing Data: {} -> {}",
                    file.path, import.path
                );
            }
            if file_lower.contains("domain") && import_lower.contains("flutter") {
                violations += 1;
                println!(
                    "  [HIGH] Domain importing Flutter: {} -> {}",
                    file.path, import.path
                );
            }
        }
    }

    if violations == 0 {
        println!("No architecture violations detected.");
    } else {
        println!("\nTotal violations: {violations}");
    }

    Ok(())
}

pub async fn run_flutter(path: &Path, config: &CodeRadarConfig) -> anyhow::Result<()> {
    let result = run_full_analysis(path, config).await?;

    println!("Flutter Analysis");
    println!("================");

    let dart_files: Vec<_> = result
        .parsed_files
        .iter()
        .filter(|f| f.language == coderadar_core::Language::Dart)
        .collect();

    println!("Dart files: {}", dart_files.len());

    for file in &dart_files {
        if file.line_count > 200 {
            println!(
                "  [MEDIUM] Large file ({} lines): {}",
                file.line_count, file.path
            );
        }

        for unit in &file.extracted_units {
            if unit.kind == coderadar_core::SymbolKind::Widget && unit.line_count > 100 {
                println!(
                    "  [MEDIUM] Large widget '{}' ({} lines): {}",
                    unit.name, unit.line_count, file.path
                );
            }
        }

        if file.content.contains("setState(") && file.content.contains("await ") {
            println!(
                "  [HIGH] Potential context-after-await: {}",
                file.path
            );
        }
    }

    Ok(())
}

pub async fn run_review(path: &Path, config: &CodeRadarConfig) -> anyhow::Result<()> {
    let result = if path.is_file() {
        analyze_single_file(path, config).await?
    } else {
        run_full_analysis(path, config).await?
    };

    print_issues("Code Review", &result.issues);
    Ok(())
}

pub async fn run_deadcode(path: &Path, config: &CodeRadarConfig) -> anyhow::Result<()> {
    let result = run_full_analysis(path, config).await?;

    println!("Dead Code Detection");
    println!("===================");

    let mut found = 0;
    for file in &result.parsed_files {
        for symbol in &file.symbol_table.symbols {
            if !matches!(
                symbol.kind,
                coderadar_core::SymbolKind::Function | coderadar_core::SymbolKind::Method
            ) {
                continue;
            }

            let is_called = file
                .call_graph
                .edges
                .values()
                .any(|c| c.contains(&symbol.name));
            let is_entry = symbol.name == "main" || symbol.name.starts_with("test_");

            if !is_called && !is_entry {
                found += 1;
                println!(
                    "  [LOW] Unused {} '{}' in {}",
                    format!("{:?}", symbol.kind).to_lowercase(),
                    symbol.name,
                    file.path
                );
            }
        }
    }

    if found == 0 {
        println!("No dead code detected.");
    } else {
        println!("\nTotal: {found} potentially unused symbols");
    }

    Ok(())
}

async fn analyze_single_file(
    path: &Path,
    config: &CodeRadarConfig,
) -> anyhow::Result<coderadar_core::AnalysisResult> {
    let language = coderadar_core::Language::from_path(path)
        .ok_or_else(|| anyhow::anyhow!("Unsupported file type: {}", path.display()))?;

    let content = std::fs::read_to_string(path)?;
    let mut parser = ParseEngine::new();
    let parsed = parser.parse_file(&path.to_string_lossy(), language, &content)?;

    let scan = coderadar_core::ScanResult {
        root: path.parent().unwrap_or(path).to_path_buf(),
        files: vec![],
        total_files: 1,
        total_lines: u64::from(parsed.line_count),
        total_bytes: parsed.byte_size as u64,
        duration_ms: 0,
        skipped_files: 0,
    };

    let engine = AnalysisEngine::with_options(AnalysisOptions {
        analyzers: config.analyzers.clone(),
    });

    Ok(engine.analyze(&scan, &[parsed]))
}

fn print_issues(title: &str, issues: &[coderadar_core::Issue]) {
    println!("{title}");
    println!("{}", "=".repeat(title.len()));
    println!("Issues found: {}", issues.len());
    println!();

    for (idx, issue) in issues.iter().enumerate() {
        println!(
            "{}. [{}] {}",
            idx + 1,
            issue.severity,
            issue.title
        );
        println!(
            "   {}:{}",
            issue.location.file_path,
            issue.location.range.start.line + 1
        );
        println!("   {}", issue.message);
        if let Some(ref s) = issue.suggestion {
            println!("   Suggestion: {s}");
        }
        println!();
    }
}
