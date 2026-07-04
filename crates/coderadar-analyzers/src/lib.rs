//! Static analysis engines for CodeRadar.

pub mod architecture;
pub mod code_smells;
pub mod complexity;
pub mod dead_code;
pub mod duplicate;
pub mod engine;
pub mod flutter;
pub mod naming;
pub mod performance;
pub mod security;
pub mod semantic_duplicate;

pub use architecture::ArchitectureAnalyzer;
pub use code_smells::CodeSmellAnalyzer;
pub use dead_code::{DeadCodeAnalyzer, DeadCodeOptions, ReachabilityResult};
pub use duplicate::DuplicateDetector;
pub use engine::{AnalysisEngine, AnalysisOptions};
pub use flutter::FlutterAnalyzer;
pub use naming::NamingAnalyzer;
pub use performance::PerformanceAnalyzer;
pub use semantic_duplicate::SemanticDuplicateDetector;
