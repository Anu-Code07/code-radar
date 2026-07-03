//! Static analysis engines for CodeRadar.

pub mod complexity;
pub mod duplicate;
pub mod engine;
pub mod security;

pub use duplicate::DuplicateDetector;
pub use engine::{AnalysisEngine, AnalysisOptions};
