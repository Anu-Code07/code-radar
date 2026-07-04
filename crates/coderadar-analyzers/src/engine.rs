use crate::architecture::ArchitectureAnalyzer;
use crate::code_smells::CodeSmellAnalyzer;
use crate::complexity::ComplexityAnalyzer;
use crate::dead_code::DeadCodeAnalyzer;
use crate::duplicate::DuplicateDetector;
use crate::flutter::FlutterAnalyzer;
use crate::naming::NamingAnalyzer;
use crate::performance::PerformanceAnalyzer;
use crate::security::SecurityAnalyzer;
use crate::semantic_duplicate::SemanticDuplicateDetector;
use coderadar_config::{AnalyzerConfig, EmbeddingConfig};
use coderadar_core::{AnalysisReport, AnalysisResult, Issue, ParsedFile, ScanResult};
use std::collections::HashSet;
use std::time::Instant;
use tracing::info;

/// Options for the analysis engine.
#[derive(Debug, Clone, Default)]
pub struct AnalysisOptions {
    pub analyzers: AnalyzerConfig,
    pub embedding: EmbeddingConfig,
}

/// Orchestrates all static analyzers.
pub struct AnalysisEngine {
    options: AnalysisOptions,
    duplicate_detector: DuplicateDetector,
    semantic_duplicate_detector: SemanticDuplicateDetector,
    security_analyzer: SecurityAnalyzer,
    complexity_analyzer: ComplexityAnalyzer,
    dead_code_analyzer: DeadCodeAnalyzer,
    architecture_analyzer: ArchitectureAnalyzer,
    flutter_analyzer: FlutterAnalyzer,
    performance_analyzer: PerformanceAnalyzer,
    code_smell_analyzer: CodeSmellAnalyzer,
    naming_analyzer: NamingAnalyzer,
}

impl AnalysisEngine {
    pub fn new() -> Self {
        Self::with_options(AnalysisOptions::default())
    }

    pub fn with_options(options: AnalysisOptions) -> Self {
        let semantic_duplicate_detector =
            SemanticDuplicateDetector::from_config(&options.embedding);

        Self {
            options,
            duplicate_detector: DuplicateDetector::new(),
            semantic_duplicate_detector,
            security_analyzer: SecurityAnalyzer,
            complexity_analyzer: ComplexityAnalyzer::new(),
            dead_code_analyzer: DeadCodeAnalyzer::new(),
            architecture_analyzer: ArchitectureAnalyzer,
            flutter_analyzer: FlutterAnalyzer,
            performance_analyzer: PerformanceAnalyzer,
            code_smell_analyzer: CodeSmellAnalyzer,
            naming_analyzer: NamingAnalyzer,
        }
    }

    fn duplicate_issues(&mut self, parsed_files: &[ParsedFile]) -> Vec<Issue> {
        let mut issues = Vec::new();

        if !self.options.analyzers.duplicate {
            return issues;
        }

        let clusters = self.duplicate_detector.find_duplicates(parsed_files);
        issues.extend(self.duplicate_detector.clusters_to_issues(&clusters));

        if self
            .semantic_duplicate_detector
            .is_enabled(&self.options.embedding)
        {
            let exact_hashes: HashSet<String> = clusters
                .iter()
                .flat_map(|c| c.units.iter().map(|u| u.structural_hash.clone()))
                .collect();

            issues.extend(
                self.semantic_duplicate_detector
                    .analyze(parsed_files, &exact_hashes),
            );
        }

        issues
    }

    fn run_analyzers(&mut self, parsed_files: &[ParsedFile]) -> Vec<Issue> {
        let mut issues = Vec::new();

        issues.extend(self.duplicate_issues(parsed_files));

        if self.options.analyzers.security {
            issues.extend(self.security_analyzer.analyze(parsed_files));
        }
        if self.options.analyzers.complexity {
            issues.extend(self.complexity_analyzer.analyze(parsed_files));
        }
        if self.options.analyzers.dead_code {
            issues.extend(self.dead_code_analyzer.analyze(parsed_files));
        }
        if self.options.analyzers.architecture {
            issues.extend(self.architecture_analyzer.analyze(parsed_files));
        }
        if self.options.analyzers.flutter {
            issues.extend(self.flutter_analyzer.analyze(parsed_files));
        }
        if self.options.analyzers.performance {
            issues.extend(self.performance_analyzer.analyze(parsed_files));
        }
        if self.options.analyzers.code_smells {
            issues.extend(self.code_smell_analyzer.analyze(parsed_files));
        }
        if self.options.analyzers.naming {
            issues.extend(self.naming_analyzer.analyze(parsed_files));
        }

        issues
    }

    /// Run all enabled analyzers on parsed files.
    pub fn analyze(&mut self, scan: &ScanResult, parsed_files: &[ParsedFile]) -> AnalysisResult {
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

    pub fn analyze_issues_only(&mut self, parsed_files: &[ParsedFile]) -> Vec<Issue> {
        self.run_analyzers(parsed_files)
    }
}

impl Default for AnalysisEngine {
    fn default() -> Self {
        Self::new()
    }
}
