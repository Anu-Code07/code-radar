//! Repository scanner with gitignore and project-aware exclusions.

pub mod filters;
pub mod walker;

pub use walker::{RepositoryScanner, ScanOptions};
