//! Static analysis engines for CodeRadar.

pub mod complexity;
pub mod dead_code;
pub mod duplicate;
pub mod engine;
pub mod security;

pub use dead_code::{DeadCodeAnalyzer, DeadCodeOptions, ReachabilityResult};
pub use duplicate::DuplicateDetector;
pub use engine::{AnalysisEngine, AnalysisOptions};
