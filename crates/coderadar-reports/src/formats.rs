use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Supported report output formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReportFormat {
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

impl ReportFormat {
    pub fn mime_type(&self) -> &'static str {
        match self {
            Self::Console => "text/plain",
            Self::Json => "application/json",
            Self::Html => "text/html",
            Self::Markdown => "text/markdown",
            Self::Sarif => "application/sarif+json",
            Self::Junit => "application/xml",
            Self::Github | Self::Gitlab | Self::Azure => "application/json",
        }
    }

    pub fn file_extension(&self) -> &'static str {
        match self {
            Self::Console => "txt",
            Self::Json | Self::Github | Self::Gitlab | Self::Azure => "json",
            Self::Html => "html",
            Self::Markdown => "md",
            Self::Sarif => "sarif",
            Self::Junit => "xml",
        }
    }
}

impl fmt::Display for ReportFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Console => write!(f, "console"),
            Self::Json => write!(f, "json"),
            Self::Html => write!(f, "html"),
            Self::Markdown => write!(f, "markdown"),
            Self::Sarif => write!(f, "sarif"),
            Self::Junit => write!(f, "junit"),
            Self::Github => write!(f, "github"),
            Self::Gitlab => write!(f, "gitlab"),
            Self::Azure => write!(f, "azure"),
        }
    }
}

impl FromStr for ReportFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "console" | "text" => Ok(Self::Console),
            "json" => Ok(Self::Json),
            "html" => Ok(Self::Html),
            "markdown" | "md" => Ok(Self::Markdown),
            "sarif" => Ok(Self::Sarif),
            "junit" | "xml" => Ok(Self::Junit),
            "github" => Ok(Self::Github),
            "gitlab" => Ok(Self::Gitlab),
            "azure" => Ok(Self::Azure),
            other => Err(format!("unknown report format: {other}")),
        }
    }
}
