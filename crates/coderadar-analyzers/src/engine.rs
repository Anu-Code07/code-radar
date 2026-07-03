use crate::complexity::ComplexityAnalyzer;
use crate::dead_code::DeadCodeAnalyzer;
use crate::duplicate::DuplicateDetector;
use crate::security::SecurityAnalyzer;
use coderadar_config::AnalyzerConfig;
use coderadar_core::{AnalysisReport, AnalysisResult, Issue, ParsedFile, ScanResult};
use std::time::Instant;
use tracing::info;

/// Options for the analysis engine.
#[derive(Debug, Clone, Default)]
pub struct AnalysisOptions {
    pub analyzers: AnalyzerConfig,
}

/// Orchestrates all static analyzers.
pub struct AnalysisEngine {
    options: AnalysisOptions,
    duplicate_detector: DuplicateDetector,
    security_analyzer: SecurityAnalyzer,
    complexity_analyzer: ComplexityAnalyzer,
    dead_code_analyzer: DeadCodeAnalyzer,
}

impl AnalysisEngine {
    pub fn new() -> Self {
        Self {
            options: AnalysisOptions::default(),
            duplicate_detector: DuplicateDetector::new(),
            security_analyzer: SecurityAnalyzer,
            complexity_analyzer: ComplexityAnalyzer::new(),
            dead_code_analyzer: DeadCodeAnalyzer::new(),
        }
    }

    pub fn with_options(options: AnalysisOptions) -> Self {
        Self {
            options,
            duplicate_detector: DuplicateDetector::new(),
            security_analyzer: SecurityAnalyzer,
            complexity_analyzer: ComplexityAnalyzer::new(),
            dead_code_analyzer: DeadCodeAnalyzer::new(),
        }
    }

    /// Run all enabled analyzers on parsed files.
    pub fn analyze(&self, scan: &ScanResult, parsed_files: &[ParsedFile]) -> AnalysisResult {
        let start = Instant::now();
        let mut issues = Vec::new();

        if self.options.analyzers.duplicate {
            issues.extend(self.duplicate_detector.analyze(parsed_files));
        }

        if self.options.analyzers.security {
            issues.extend(self.security_analyzer.analyze(parsed_files));
        }

        if self.options.analyzers.complexity {
            issues.extend(self.complexity_analyzer.analyze(parsed_files));
        }

        if self.options.analyzers.dead_code {
            issues.extend(self.dead_code_analyzer.analyze(parsed_files));
        }

        let duration_ms = start.elapsed().as_millis() as u64;

        let mut report = AnalysisReport::new(scan.root.to_string_lossy());
        report.issues = issues.clone();
        report.files_analyzed = parsed_files.len() as u64;
        report.lines_analyzed = scan.total_lines;
        report.duration_ms = duration_ms;

        info!(
            issues = issues.len(),
            duration_ms = duration_ms,
            "analysis complete"
        );

        AnalysisResult {
            scan: scan.clone(),
            parsed_files: parsed_files.to_vec(),
            issues,
            report,
        }
    }

    pub fn analyze_issues_only(&self, parsed_files: &[ParsedFile]) -> Vec<Issue> {
        let mut issues = Vec::new();

        if self.options.analyzers.duplicate {
            issues.extend(self.duplicate_detector.analyze(parsed_files));
        }
        if self.options.analyzers.security {
            issues.extend(self.security_analyzer.analyze(parsed_files));
        }
        if self.options.analyzers.complexity {
            issues.extend(self.complexity_analyzer.analyze(parsed_files));
        }
        if self.options.analyzers.dead_code {
            issues.extend(self.dead_code_analyzer.analyze(parsed_files));
        }

        issues
    }
}

impl Default for AnalysisEngine {
    fn default() -> Self {
        Self::new()
    }
}
