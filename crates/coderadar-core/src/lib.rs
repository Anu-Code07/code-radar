//! Core types, traits, and shared domain models for CodeRadar.

pub mod error;
pub mod issue;
pub mod language;
pub mod location;
pub mod result;
pub mod severity;
pub mod symbol;

pub use error::{CodeRadarError, CodeRadarResult};
pub use issue::{AnalysisReport, Issue, IssueCategory, IssueId, ReviewResult};
pub use language::Language;
pub use location::{Location, Position, Range, Span};
pub use result::{AnalysisResult, BenchmarkMetrics, DuplicateCluster, ScanResult, ScannedFile};
pub use severity::Severity;
pub use symbol::{
    CallGraph, DependencyGraph, ExtractedUnit, ImportInfo, ParsedFile, Symbol, SymbolKind,
    SymbolTable,
};
