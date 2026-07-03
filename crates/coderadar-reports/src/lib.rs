//! Report generation in multiple formats.

pub mod console;
pub mod formats;
pub mod generator;

pub use formats::ReportFormat;
pub use generator::ReportGenerator;
