//! Static analysis engines for CodeRadar.

pub mod architecture;
pub mod complexity;
pub mod duplicate;
pub mod engine;
pub mod flutter;
pub mod flutter_bloc;
pub mod flutter_riverpod;
pub mod issue_helpers;
pub mod react;
pub mod security;

pub use architecture::ArchitectureAnalyzer;
pub use duplicate::DuplicateDetector;
pub use engine::{AnalysisEngine, AnalysisOptions};
pub use flutter::FlutterAnalyzer;
pub use flutter_bloc::BlocAnalyzer;
pub use flutter_riverpod::RiverpodAnalyzer;
pub use react::ReactAnalyzer;
