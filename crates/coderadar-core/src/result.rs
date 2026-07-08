use crate::issue::{AnalysisReport, Issue};
use crate::symbol::ParsedFile;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Scanned file metadata from repository walk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScannedFile {
    pub path: PathBuf,
    pub relative_path: String,
    pub language: Option<crate::language::Language>,
    pub content_hash: String,
    pub line_count: u32,
    pub byte_size: u64,
    pub is_test: bool,
    pub is_generated: bool,
}

/// Result of scanning a repository.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub root: PathBuf,
    pub files: Vec<ScannedFile>,
    pub total_files: u64,
    pub total_lines: u64,
    pub total_bytes: u64,
    pub duration_ms: u64,
    pub skipped_files: u64,
}

/// Combined analysis result from all analyzers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResult {
    pub scan: ScanResult,
    pub parsed_files: Vec<ParsedFile>,
    pub issues: Vec<Issue>,
    pub report: AnalysisReport,
}

/// Duplicate code cluster.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateCluster {
    pub structural_hash: String,
    pub similarity: f32,
    pub units: Vec<crate::symbol::ExtractedUnit>,
    pub recommended_abstraction: Option<String>,
}

/// Benchmark metrics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkMetrics {
    pub scan_time_ms: u64,
    pub parse_time_ms: u64,
    pub analyze_time_ms: u64,
    pub embedding_time_ms: u64,
    pub ai_time_ms: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub files_per_second: f64,
    pub lines_per_second: f64,
    pub memory_bytes: u64,
}
