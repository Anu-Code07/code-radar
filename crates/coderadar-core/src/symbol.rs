use crate::language::Language;
use crate::location::{Location, Span};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Kind of symbol extracted from source code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SymbolKind {
    Function,
    Method,
    Class,
    Struct,
    Enum,
    Interface,
    Trait,
    Widget,
    Variable,
    Constant,
    Import,
    Export,
    Extension,
    Bloc,
    Cubit,
    Provider,
    Hook,
    Repository,
    UseCase,
    Module,
    Namespace,
    Annotation,
    Comment,
    Other,
}

/// A named symbol extracted from source code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    pub location: Location,
    pub span: Span,
    pub parent: Option<String>,
    pub modifiers: Vec<String>,
    pub annotations: Vec<String>,
    pub signature: Option<String>,
    pub body_hash: Option<String>,
    pub normalized_body: Option<String>,
}

/// Import or export statement metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportInfo {
    pub path: String,
    pub alias: Option<String>,
    pub is_export: bool,
    pub location: Location,
}

/// Extracted code unit suitable for duplicate detection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractedUnit {
    pub id: String,
    pub name: String,
    pub kind: SymbolKind,
    pub language: Language,
    pub file_path: String,
    pub location: Location,
    pub span: Span,
    pub source: String,
    pub normalized_source: String,
    pub structural_hash: String,
    pub line_count: u32,
}

/// Symbol table for a single parsed file.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SymbolTable {
    pub symbols: Vec<Symbol>,
    pub imports: Vec<ImportInfo>,
    pub exports: Vec<ImportInfo>,
}

/// Call graph edges: caller -> callees.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CallGraph {
    pub edges: HashMap<String, HashSet<String>>,
}

impl CallGraph {
    pub fn add_call(&mut self, caller: impl Into<String>, callee: impl Into<String>) {
        self.edges
            .entry(caller.into())
            .or_default()
            .insert(callee.into());
    }

    pub fn callees(&self, caller: &str) -> Option<&HashSet<String>> {
        self.edges.get(caller)
    }
}

/// Dependency graph between modules/files.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DependencyGraph {
    pub edges: HashMap<String, HashSet<String>>,
}

impl DependencyGraph {
    pub fn add_dependency(&mut self, from: impl Into<String>, to: impl Into<String>) {
        self.edges.entry(from.into()).or_default().insert(to.into());
    }

    pub fn dependencies(&self, module: &str) -> Option<&HashSet<String>> {
        self.edges.get(module)
    }
}

/// Fully parsed source file with AST-derived metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedFile {
    pub path: String,
    pub language: Language,
    pub content: String,
    pub content_hash: String,
    pub line_count: u32,
    pub byte_size: usize,
    pub symbol_table: SymbolTable,
    pub extracted_units: Vec<ExtractedUnit>,
    pub call_graph: CallGraph,
    pub dependency_graph: DependencyGraph,
    pub parse_errors: Vec<String>,
}
