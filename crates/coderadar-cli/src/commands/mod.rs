//! CodeRadar CLI commands.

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
        /// Reviewer role for AI-powered review
        #[arg(long, default_value = "principal_engineer")]
        role: ReviewRoleArg,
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

/// AI review role for PR review.
#[derive(Debug, Clone, clap::ValueEnum)]
pub enum ReviewRoleArg {
    PrincipalEngineer,
    StaffFlutterEngineer,
    CompilerEngineer,
    SecurityEngineer,
    ArchitectureReviewer,
}

impl From<ReviewRoleArg> for coderadar_ai::ReviewRole {
    fn from(arg: ReviewRoleArg) -> Self {
        match arg {
            ReviewRoleArg::PrincipalEngineer => Self::PrincipalEngineer,
            ReviewRoleArg::StaffFlutterEngineer => Self::StaffFlutterEngineer,
            ReviewRoleArg::CompilerEngineer => Self::CompilerEngineer,
            ReviewRoleArg::SecurityEngineer => Self::SecurityEngineer,
            ReviewRoleArg::ArchitectureReviewer => Self::ArchitectureReviewer,
        }
    }
}
