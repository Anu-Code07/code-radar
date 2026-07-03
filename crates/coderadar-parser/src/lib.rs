//! Tree-sitter based multi-language parser for CodeRadar.

pub mod extractor;
pub mod languages;
pub mod normalizer;
pub mod parser;
pub mod registry;

pub use parser::{ParseEngine, ParseOptions};
pub use registry::LanguageRegistry;
