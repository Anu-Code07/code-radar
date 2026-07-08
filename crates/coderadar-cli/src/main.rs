mod commands;

use clap::Parser;
use commands::{analyze, benchmark, init, report, scan, ai::{self, AiAction}, CacheAction, Cli, Commands, AiCommands};
use coderadar_config::{ConfigLoader, CodeRadarConfig};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    init_tracing(cli.verbose);

    let config = load_config(&cli)?;

    match cli.command {
        Commands::Scan { path } => scan::run_scan(&path, &config).await,
        Commands::Review { path } => analyze::run_review(&path, &config).await,
        Commands::ReviewPr { path } => {
            let diff = std::fs::read_to_string(&path)?;
            if config.ai.enabled {
                let engine = coderadar_ai::AiEngine::try_new(&config)
                    .map_err(|e| anyhow::anyhow!("{e}"))?;
                let review = engine
                    .review_pr(&diff, coderadar_ai::ReviewRole::PrincipalEngineer)
                    .await
                    .map_err(|e| anyhow::anyhow!("{e}"))?;
                ai::print_pr_review_public(&review);
            } else {
                println!("PR Review: {} ({} bytes)", path.display(), diff.len());
                println!("Enable [ai] in coderadar.toml and set CODERADAR_API_KEY for Groq.");
                println!("Or use: coderadar ai review-pr {}", path.display());
            }
            Ok(())
        }
        Commands::Duplicate { path } => analyze::run_duplicate(&path, &config).await,
        Commands::Architecture { path } => analyze::run_architecture(&path, &config).await,
        Commands::Flutter { path } => analyze::run_flutter(&path, &config).await,
        Commands::React { path } => analyze::run_react(&path, &config).await,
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
                let issue = result
                    .issues
                    .iter()
                    .find(|i| i.rule_id == rule_id);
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
        Commands::Ai { action } => match action {
            AiCommands::Rules { path } => {
                ai::run_ai_command(AiAction::Rules, &path, &config).await
            }
            AiCommands::DesignSystem { path, hints } => {
                ai::run_ai_command(AiAction::DesignSystem { hints }, &path, &config).await
            }
            AiCommands::Accessibility { path } => {
                ai::run_ai_command(AiAction::Accessibility, &path, &config).await
            }
            AiCommands::Consistency { path } => {
                ai::run_ai_command(AiAction::Consistency, &path, &config).await
            }
            AiCommands::Components { path } => {
                ai::run_ai_command(AiAction::Components, &path, &config).await
            }
            AiCommands::ReviewPr { path, role } => {
                ai::run_ai_command(
                    AiAction::ReviewPr {
                        diff_path: path.clone(),
                        role: ai::parse_review_role(&role),
                    },
                    path.parent().unwrap_or(&path),
                    &config,
                )
                .await
            }
            AiCommands::I18n { path } => {
                ai::run_ai_command(AiAction::I18n, &path, &config).await
            }
            AiCommands::Performance { path } => {
                ai::run_ai_command(AiAction::Performance, &path, &config).await
            }
            AiCommands::Responsive { path } => {
                ai::run_ai_command(AiAction::Responsive, &path, &config).await
            }
            AiCommands::ErrorStates { path } => {
                ai::run_ai_command(AiAction::ErrorStates, &path, &config).await
            }
            AiCommands::Navigation { path } => {
                ai::run_ai_command(AiAction::Navigation, &path, &config).await
            }
            AiCommands::StateManagement { path } => {
                ai::run_ai_command(AiAction::StateManagement, &path, &config).await
            }
            AiCommands::SecurityUi { path } => {
                ai::run_ai_command(AiAction::SecurityUi, &path, &config).await
            }
            AiCommands::ApiUsage { path } => {
                ai::run_ai_command(AiAction::ApiUsage, &path, &config).await
            }
            AiCommands::TestGaps { path } => {
                ai::run_ai_command(AiAction::TestGaps, &path, &config).await
            }
        },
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
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new(default_level)),
        )
        .with_target(false)
        .init();
}
