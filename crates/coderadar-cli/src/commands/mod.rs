//! CodeRadar CLI commands.

pub mod ai;
pub mod analyze;
pub mod benchmark;
pub mod init;
pub mod report;
pub mod scan;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// CodeRadar - AI-Powered Static Analysis & Code Reuse CLI
#[derive(Parser, Debug)]
#[command(
    name = "coderadar",
    version,
    about = "AI-Powered Static Analysis & Code Reuse CLI",
    long_about = "CodeRadar analyzes repositories for duplicate code, security issues, \
                  architecture violations, complexity, and more. Supports MCP for Claude Desktop and Cursor."
)]
pub struct Cli {
    /// Increase logging verbosity (-v, -vv, -vvv)
    #[arg(short, long, action = clap::ArgAction::Count, global = true)]
    pub verbose: u8,

    /// Configuration file path
    #[arg(short, long, global = true)]
    pub config: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Scan a repository for analyzable source files
    Scan {
        /// Repository path (default: current directory)
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Review a single file
    Review {
        /// File path to review
        path: PathBuf,
    },

    /// Review a pull request from a diff/patch file
    ReviewPr {
        /// Path to diff or patch file
        path: PathBuf,
    },

    /// Find duplicate code in a repository
    Duplicate {
        /// Repository path
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Analyze architecture violations
    Architecture {
        /// Repository path
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Flutter-specific analysis
    Flutter {
        /// Repository or file path
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// React/TypeScript frontend analysis
    React {
        /// Repository or file path
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Analyze code complexity
    Complexity {
        /// Repository or file path
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Security vulnerability scan
    Security {
        /// Repository or file path
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Find dead/unused code
    Deadcode {
        /// Repository path
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Explain a specific issue in a file
    Explain {
        /// File path
        path: PathBuf,
        /// Rule ID to explain
        #[arg(long)]
        rule: Option<String>,
    },

    /// Generate analysis report
    Report {
        /// Output format
        format: ReportFormatArg,
        /// Repository path
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Output file (stdout if not specified)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Clear analysis cache
    Cache {
        #[command(subcommand)]
        action: CacheAction,
    },

    /// Check installation and configuration
    Doctor,

    /// Run performance benchmarks
    Benchmark {
        /// Repository path
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Initialize coderadar.toml in a project
    Init {
        /// Project directory
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Start MCP server for Claude Desktop / Cursor
    Mcp,

    /// AI-powered reviews (requires [ai] enabled + Groq/Ollama/OpenRouter)
    Ai {
        #[command(subcommand)]
        action: AiCommands,
    },
}

#[derive(Subcommand, Debug)]
pub enum AiCommands {
    /// Review UI code against `.coderadar/rules.md` custom rules
    Rules {
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Detect design system and find non-compliant widgets/components
    DesignSystem {
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Optional hint about your design system (e.g. "Material 3 + Acme tokens")
        #[arg(long)]
        hints: Option<String>,
    },

    /// AI accessibility review for Flutter/React UI
    Accessibility {
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Find inconsistent UI patterns across components
    Consistency {
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Inventory and categorize all UI components/widgets
    Components {
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// AI-powered PR review (uses custom rules if present)
    ReviewPr {
        /// Path to diff or patch file
        path: PathBuf,
        /// Reviewer role: principal, flutter, security, architecture
        #[arg(long, default_value = "principal")]
        role: String,
    },

    /// Find hardcoded strings and i18n issues
    I18n {
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// UI performance anti-patterns (rebuilds, heavy build, missing memo)
    Performance {
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Responsive layout issues (hardcoded sizes, missing breakpoints)
    Responsive {
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Missing loading/error/empty states
    ErrorStates {
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Navigation anti-patterns (routes, deep links, guards)
    Navigation {
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// State management issues in UI and bloc/provider files
    StateManagement {
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// UI security issues (PII, tokens in widgets)
    SecurityUi {
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// API calls and integration issues in presentation layer
    ApiUsage {
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Find widgets/components missing tests
    TestGaps {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
}

#[derive(Subcommand, Debug)]
pub enum CacheAction {
    /// Clear all cached analysis data
    Clear,
    /// Show cache statistics
    Stats,
}

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum ReportFormatArg {
    Console,
    Json,
    Html,
    Markdown,
    Sarif,
    Junit,
    Github,
    Gitlab,
    Azure,
}

impl From<ReportFormatArg> for coderadar_reports::ReportFormat {
    fn from(arg: ReportFormatArg) -> Self {
        match arg {
            ReportFormatArg::Console => Self::Console,
            ReportFormatArg::Json => Self::Json,
            ReportFormatArg::Html => Self::Html,
            ReportFormatArg::Markdown => Self::Markdown,
            ReportFormatArg::Sarif => Self::Sarif,
            ReportFormatArg::Junit => Self::Junit,
            ReportFormatArg::Github => Self::Github,
            ReportFormatArg::Gitlab => Self::Gitlab,
            ReportFormatArg::Azure => Self::Azure,
        }
    }
}
