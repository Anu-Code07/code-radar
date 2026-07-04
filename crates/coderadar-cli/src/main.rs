mod commands;

use clap::Parser;
use coderadar_config::{CodeRadarConfig, ConfigLoader};
use commands::{analyze, benchmark, init, report, scan, CacheAction, Cli, Commands};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    init_tracing(cli.verbose);

    let config = load_config(&cli)?;

    match cli.command {
        Commands::Scan { path } => scan::run_scan(&path, &config).await,
        Commands::Review { path } => analyze::run_review(&path, &config).await,
        Commands::ReviewPr { path, role } => {
            let diff = std::fs::read_to_string(&path)?;
            let review_role: coderadar_ai::ReviewRole = role.into();
            let result =
                coderadar_ai::review_pr(&config, &diff, review_role, Some(&path.to_string_lossy()))
                    .await?;

            println!("PR Review — {}", coderadar_ai::role_label(review_role));
            println!("{}", "=".repeat(40));
            println!("Summary: {}", result.summary);
            println!("Confidence: {:.0}%", result.confidence * 100.0);
            println!();

            if !result.blocking_issues.is_empty() {
                println!("Blocking issues ({}):", result.blocking_issues.len());
                for issue in &result.blocking_issues {
                    println!("  [{}] {} — {}", issue.severity, issue.title, issue.message);
                }
                println!();
            }

            if !result.non_blocking_issues.is_empty() {
                println!(
                    "Non-blocking issues ({}):",
                    result.non_blocking_issues.len()
                );
                for issue in &result.non_blocking_issues {
                    println!("  [{}] {} — {}", issue.severity, issue.title, issue.message);
                }
                println!();
            }

            if !result.suggestions.is_empty() {
                println!("Suggestions ({}):", result.suggestions.len());
                for issue in &result.suggestions {
                    println!("  {} — {}", issue.title, issue.message);
                }
            }

            Ok(())
        }
        Commands::Duplicate { path } => analyze::run_duplicate(&path, &config).await,
        Commands::Architecture { path } => analyze::run_architecture(&path, &config).await,
        Commands::Flutter { path } => analyze::run_flutter(&path, &config).await,
        Commands::Complexity { path } => analyze::run_complexity(&path, &config).await,
        Commands::Security { path } => analyze::run_security(&path, &config).await,
        Commands::Deadcode { path } => analyze::run_deadcode(&path, &config).await,
        Commands::Explain { path, rule } => {
            let result = analyze::run_full_analysis(
                if path.is_file() {
                    path.parent().unwrap_or(&path)
                } else {
                    &path
                },
                &config,
            )
            .await?;

            if let Some(rule_id) = rule {
                let issue = result.issues.iter().find(|i| i.rule_id == rule_id);
                if let Some(issue) = issue {
                    println!("Issue: {}", issue.title);
                    println!("Severity: {}", issue.severity);
                    println!("Message: {}", issue.message);
                    if let Some(ref s) = issue.suggestion {
                        println!("Suggestion: {s}");
                    }
                } else {
                    println!("Issue with rule '{rule_id}' not found.");
                }
            } else {
                println!("Use --rule <rule_id> to explain a specific issue.");
                for issue in &result.issues {
                    println!("  {} - {}", issue.rule_id, issue.title);
                }
            }
            Ok(())
        }
        Commands::Report {
            format,
            path,
            output,
        } => report::run_report(&path, format, output.as_deref(), &config).await,
        Commands::Cache { action } => match action {
            CacheAction::Clear => init::run_cache_clear().await,
            CacheAction::Stats => init::run_cache_stats().await,
        },
        Commands::Doctor => init::run_doctor().await,
        Commands::Benchmark { path } => benchmark::run_benchmark(&path, &config).await,
        Commands::Init { path } => init::run_init(&path).await,
        Commands::Mcp => init::run_mcp().await,
    }
}

fn load_config(cli: &Cli) -> anyhow::Result<CodeRadarConfig> {
    if let Some(ref config_path) = cli.config {
        Ok(ConfigLoader::load_from_file(config_path)?)
    } else {
        let cwd = std::env::current_dir()?;
        Ok(ConfigLoader::load_from_dir(&cwd)?)
    }
}

fn init_tracing(verbosity: u8) {
    let default_level = match verbosity {
        0 => "warn",
        1 => "info",
        2 => "debug",
        _ => "trace",
    };

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_level)),
        )
        .with_target(false)
        .init();
}
