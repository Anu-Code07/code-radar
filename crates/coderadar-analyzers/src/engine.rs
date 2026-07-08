use crate::architecture::ArchitectureAnalyzer;
use crate::complexity::ComplexityAnalyzer;
use crate::duplicate::DuplicateDetector;
use crate::flutter::FlutterAnalyzer;
use crate::react::ReactAnalyzer;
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
    architecture_analyzer: ArchitectureAnalyzer,
    flutter_analyzer: FlutterAnalyzer,
    react_analyzer: ReactAnalyzer,
}

impl AnalysisEngine {
    pub fn new() -> Self {
        Self::with_options(AnalysisOptions::default())
    }

    pub fn with_options(options: AnalysisOptions) -> Self {
        Self {
            options,
            duplicate_detector: DuplicateDetector::new(),
            security_analyzer: SecurityAnalyzer,
            complexity_analyzer: ComplexityAnalyzer::new(),
            architecture_analyzer: ArchitectureAnalyzer,
            flutter_analyzer: FlutterAnalyzer::new(),
            react_analyzer: ReactAnalyzer,
        }
    }

    fn run_analyzers(&self, parsed_files: &[ParsedFile]) -> Vec<Issue> {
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
        if self.options.analyzers.architecture {
            issues.extend(self.architecture_analyzer.analyze(parsed_files));
        }
        if self.options.analyzers.flutter {
            issues.extend(self.flutter_analyzer.analyze(parsed_files));
        }
        if self.options.analyzers.react {
            issues.extend(self.react_analyzer.analyze(parsed_files));
        }

        issues
    }

    /// Run all enabled analyzers on parsed files.
    pub fn analyze(&self, scan: &ScanResult, parsed_files: &[ParsedFile]) -> AnalysisResult {
        let start = Instant::now();
        let issues = self.run_analyzers(parsed_files);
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
        self.run_analyzers(parsed_files)
    }
}

impl Default for AnalysisEngine {
    fn default() -> Self {
        Self::new()
    }
}
