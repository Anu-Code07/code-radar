use crate::extractor::AstExtractor;
use crate::registry::LanguageRegistry;
use coderadar_core::{
    CallGraph, CodeRadarError, Language, ParsedFile, ScanResult, ScannedFile,
};
use rayon::prelude::*;
use std::time::Instant;
use thiserror::Error;
use tracing::{debug, info, warn};

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("unsupported language for file: {0}")]
    UnsupportedLanguage(String),
    #[error("failed to read file {path}: {source}")]
    ReadFile {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("parse failed for {path}: {message}")]
    ParseFailed { path: String, message: String },
}

/// Options for the parse engine.
#[derive(Debug, Clone)]
pub struct ParseOptions {
    pub parallel: bool,
    pub build_call_graph: bool,
}

impl Default for ParseOptions {
    fn default() -> Self {
        Self {
            parallel: true,
            build_call_graph: true,
        }
    }
}

/// Multi-language parse engine using Tree-sitter.
pub struct ParseEngine {
    registry: LanguageRegistry,
    options: ParseOptions,
}

impl ParseEngine {
    pub fn new() -> Self {
        Self {
            registry: LanguageRegistry::new(),
            options: ParseOptions::default(),
        }
    }

    pub fn with_options(mut self, options: ParseOptions) -> Self {
        self.options = options;
        self
    }

    /// Parse a single file.
    pub fn parse_file(
        &mut self,
        path: &str,
        language: Language,
        content: &str,
    ) -> Result<ParsedFile, ParseError> {
        let content_hash = blake3::hash(content.as_bytes()).to_hex().to_string();
        let line_count = content.lines().count() as u32;
        let byte_size = content.len();

        let mut parse_errors = Vec::new();

        let tree = match self.registry.parse(language, content) {
            Some(tree) => tree,
            None => {
                return Err(ParseError::ParseFailed {
                    path: path.to_string(),
                    message: "tree-sitter parse returned None".to_string(),
                });
            }
        };

        if tree.root_node().has_error() {
            parse_errors.push("syntax errors detected in AST".to_string());
            warn!(path = path, "parse tree contains errors");
        }

        let extractor = AstExtractor::new(language, path, content);
        let (symbol_table, extracted_units, dependency_graph) = extractor.extract(&tree);

        let call_graph = if self.options.build_call_graph {
            self.build_call_graph(&symbol_table, content, language)
        } else {
            CallGraph::default()
        };

        Ok(ParsedFile {
            path: path.to_string(),
            language,
            content: content.to_string(),
            content_hash,
            line_count,
            byte_size,
            symbol_table,
            extracted_units,
            call_graph,
            dependency_graph,
            parse_errors,
        })
    }

    /// Parse all files from a scan result.
    pub fn parse_scan_result(&mut self, scan: &ScanResult) -> Vec<ParsedFile> {
        let start = Instant::now();
        let files: Vec<&ScannedFile> = scan.files.iter().collect();

        let parsed: Vec<ParsedFile> = if self.options.parallel {
            files
                .par_iter()
                .filter_map(|file| {
                    let mut engine = ParseEngine::new();
                    engine.parse_scanned_file(file)
                })
                .collect()
        } else {
            files
                .iter()
                .filter_map(|file| self.parse_scanned_file(file))
                .collect()
        };

        info!(
            files = parsed.len(),
            duration_ms = start.elapsed().as_millis(),
            "parsing complete"
        );

        parsed
    }

    fn parse_scanned_file(&mut self, file: &ScannedFile) -> Option<ParsedFile> {
        let language = file.language?;
        if !self.registry.supports(language) {
            debug!(path = %file.relative_path, "unsupported language");
            return None;
        }

        let content = match std::fs::read_to_string(&file.path) {
            Ok(c) => c,
            Err(e) => {
                warn!(path = %file.path.display(), error = %e, "failed to read file");
                return None;
            }
        };

        match self.parse_file(&file.relative_path, language, &content) {
            Ok(parsed) => Some(parsed),
            Err(e) => {
                warn!(path = %file.relative_path, error = %e, "parse failed");
                None
            }
        }
    }

    fn build_call_graph(
        &self,
        symbol_table: &coderadar_core::SymbolTable,
        content: &str,
        _language: Language,
    ) -> CallGraph {
        let mut graph = CallGraph::default();
        let function_names: Vec<&str> = symbol_table
            .symbols
            .iter()
            .filter(|s| {
                matches!(
                    s.kind,
                    coderadar_core::SymbolKind::Function | coderadar_core::SymbolKind::Method
                )
            })
            .map(|s| s.name.as_str())
            .collect();

        for symbol in &symbol_table.symbols {
            if !matches!(
                symbol.kind,
                coderadar_core::SymbolKind::Function | coderadar_core::SymbolKind::Method
            ) {
                continue;
            }

            let body_start = symbol.span.start_byte;
            let body_end = symbol.span.end_byte.min(content.len());
            if body_start >= body_end {
                continue;
            }
            let body = &content[body_start..body_end];

            for callee in &function_names {
                if *callee != symbol.name.as_str() && body.contains(callee) {
                    graph.add_call(&symbol.name, *callee);
                }
            }
        }

        graph
    }
}

impl Default for ParseEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl From<ParseError> for CodeRadarError {
    fn from(err: ParseError) -> Self {
        match err {
            ParseError::UnsupportedLanguage(p) => CodeRadarError::UnsupportedLanguage(p),
            ParseError::ReadFile { path, source } => CodeRadarError::Parse {
                path,
                message: source.to_string(),
            },
            ParseError::ParseFailed { path, message } => {
                CodeRadarError::Parse { path, message }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rust_file() {
        let mut engine = ParseEngine::new();
        let source = "fn main() { println!(\"hello\"); }";
        let result = engine
            .parse_file("main.rs", Language::Rust, source)
            .unwrap();
        assert_eq!(result.language, Language::Rust);
        assert!(!result.content_hash.is_empty());
    }

    #[test]
    fn parses_python_file() {
        let mut engine = ParseEngine::new();
        let source = "def hello():\n    print('world')\n";
        let result = engine
            .parse_file("main.py", Language::Python, source)
            .unwrap();
        assert!(!result.extracted_units.is_empty() || !result.symbol_table.symbols.is_empty());
    }
}
