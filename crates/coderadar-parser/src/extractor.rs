use crate::languages::{extractable_node_types, import_node_types, node_type_to_symbol_kind};
use crate::normalizer::{normalize_source, structural_hash};
use coderadar_core::{
    DependencyGraph, ExtractedUnit, ImportInfo, Language, Location, Position, Range, Span, Symbol,
    SymbolKind, SymbolTable,
};
use tree_sitter::{Node, Tree};

/// Extract symbols, imports, and code units from a parsed tree.
pub struct AstExtractor {
    language: Language,
    file_path: String,
    source: String,
}

impl AstExtractor {
    pub fn new(
        language: Language,
        file_path: impl Into<String>,
        source: impl Into<String>,
    ) -> Self {
        Self {
            language,
            file_path: file_path.into(),
            source: source.into(),
        }
    }

    pub fn extract(&self, tree: &Tree) -> (SymbolTable, Vec<ExtractedUnit>, DependencyGraph) {
        let root = tree.root_node();
        let mut symbols = Vec::new();
        let mut imports = Vec::new();
        let mut exports = Vec::new();
        let mut units = Vec::new();
        let mut dependency_graph = DependencyGraph::default();

        self.walk_node(root, &mut symbols, &mut imports, &mut exports, &mut units);

        for import in &imports {
            dependency_graph.add_dependency(&self.file_path, &import.path);
        }

        let symbol_table = SymbolTable {
            symbols,
            imports,
            exports,
        };

        (symbol_table, units, dependency_graph)
    }

    fn walk_node(
        &self,
        node: Node,
        symbols: &mut Vec<Symbol>,
        imports: &mut Vec<ImportInfo>,
        exports: &mut Vec<ImportInfo>,
        units: &mut Vec<ExtractedUnit>,
    ) {
        let node_type = node.kind();
        let extractable = extractable_node_types(self.language);
        let import_types = import_node_types(self.language);

        if extractable.contains(&node_type) {
            if let Some(symbol) = self.extract_symbol(node) {
                if let Some(unit) = self.extract_unit(node, &symbol) {
                    units.push(unit);
                }
                symbols.push(symbol);
            }
        }

        if import_types.contains(&node_type) {
            if let Some(import) = self.extract_import(node) {
                if import.is_export {
                    exports.push(import);
                } else {
                    imports.push(import);
                }
            }
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.walk_node(child, symbols, imports, exports, units);
        }
    }

    fn extract_symbol(&self, node: Node) -> Option<Symbol> {
        let name = self
            .extract_name(node)
            .unwrap_or_else(|| "anonymous".to_string());
        let kind = self.infer_symbol_kind(node);
        let location = self.node_location(node);
        let span = self.node_span(node);
        let source = self.node_text(node);
        let normalized = normalize_source(&source, self.language);
        let hash = structural_hash(&normalized);

        Some(Symbol {
            name,
            kind,
            location,
            span,
            parent: None,
            modifiers: self.extract_modifiers(node),
            annotations: self.extract_annotations(node),
            signature: self.extract_signature(node),
            body_hash: Some(hash),
            normalized_body: Some(normalized),
        })
    }

    fn extract_unit(&self, node: Node, symbol: &Symbol) -> Option<ExtractedUnit> {
        let source = self.node_text(node);
        let normalized = normalize_source(&source, self.language);
        let hash = structural_hash(&normalized);
        let line_count = symbol.location.range.span_lines();

        Some(ExtractedUnit {
            id: format!("{}:{}", self.file_path, symbol.name),
            name: symbol.name.clone(),
            kind: symbol.kind,
            language: self.language,
            file_path: self.file_path.clone(),
            location: symbol.location.clone(),
            span: symbol.span,
            source,
            normalized_source: normalized,
            structural_hash: hash,
            line_count,
        })
    }

    fn extract_import(&self, node: Node) -> Option<ImportInfo> {
        let text = self.node_text(node);
        let path = self.extract_import_path(&text);
        let is_export = node.kind().contains("export") || text.starts_with("export");

        Some(ImportInfo {
            path,
            alias: None,
            is_export,
            location: self.node_location(node),
        })
    }

    fn extract_name(&self, node: Node) -> Option<String> {
        // Try common field names for identifiers
        for field in ["name", "declarator", "identifier"] {
            if let Some(child) = node.child_by_field_name(field) {
                let text = self.node_text(child);
                if !text.is_empty() {
                    return Some(text);
                }
            }
        }

        // Walk children looking for identifier nodes
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if child.kind().contains("identifier") || child.kind().contains("name") {
                let text = self.node_text(child);
                if !text.is_empty() && text != "anonymous" {
                    return Some(text);
                }
            }
        }

        None
    }

    fn infer_symbol_kind(&self, node: Node) -> SymbolKind {
        let kind = node_type_to_symbol_kind(self.language, node.kind());
        let text = self.node_text(node);

        if self.language == Language::Dart {
            if text.contains("extends StatelessWidget") || text.contains("extends StatefulWidget") {
                return SymbolKind::Widget;
            }
            if text.contains("Bloc") && text.contains("extends") {
                return SymbolKind::Bloc;
            }
            if text.contains("Cubit") && text.contains("extends") {
                return SymbolKind::Cubit;
            }
            if text.contains("Repository") {
                return SymbolKind::Repository;
            }
            if text.contains("Provider") {
                return SymbolKind::Provider;
            }
        }

        kind
    }

    fn extract_modifiers(&self, node: Node) -> Vec<String> {
        let text = self.node_text(node);
        let mut modifiers = Vec::new();
        for m in [
            "pub",
            "async",
            "const",
            "static",
            "final",
            "abstract",
            "override",
            "private",
            "public",
            "protected",
            "open",
            "sealed",
            "data",
        ] {
            if text.contains(m) {
                modifiers.push(m.to_string());
            }
        }
        modifiers
    }

    fn extract_annotations(&self, node: Node) -> Vec<String> {
        let text = self.node_text(node);
        let mut annotations = Vec::new();
        for line in text.lines().take(5) {
            let trimmed = line.trim();
            if trimmed.starts_with('@') {
                annotations.push(trimmed.to_string());
            }
        }
        annotations
    }

    fn extract_signature(&self, node: Node) -> Option<String> {
        if let Some(body) = node.child_by_field_name("body") {
            let full = self.node_text(node);
            let body_text = self.node_text(body);
            let sig = full.trim_end_matches(&body_text).trim().to_string();
            if !sig.is_empty() {
                return Some(sig);
            }
        }
        None
    }

    fn extract_import_path(&self, text: &str) -> String {
        text.trim()
            .trim_start_matches("import")
            .trim_start_matches("export")
            .trim_start_matches("use")
            .trim_start_matches("from")
            .trim_start_matches("package:")
            .trim_matches(|c| c == '"' || c == '\'' || c == ';' || c == ' ')
            .to_string()
    }

    fn node_text(&self, node: Node) -> String {
        node.utf8_text(self.source.as_bytes())
            .unwrap_or("")
            .to_string()
    }

    fn node_location(&self, node: Node) -> Location {
        Location::new(
            &self.file_path,
            Range::new(
                Position::new(
                    node.start_position().row as u32,
                    node.start_position().column as u32,
                ),
                Position::new(
                    node.end_position().row as u32,
                    node.end_position().column as u32,
                ),
            ),
        )
    }

    fn node_span(&self, node: Node) -> Span {
        Span::new(node.start_byte(), node.end_byte())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::LanguageRegistry;

    #[test]
    fn extracts_rust_functions() {
        let source = r#"
fn hello() {
    println!("world");
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}
"#;
        let mut registry = LanguageRegistry::new();
        let tree = registry.parse(Language::Rust, source).unwrap();
        let extractor = AstExtractor::new(Language::Rust, "main.rs", source);
        let (table, units, _) = extractor.extract(&tree);
        assert!(table.symbols.len() >= 2);
        assert!(units.len() >= 2);
    }

    #[test]
    fn extracts_dart_widgets() {
        let source = r#"
import 'package:flutter/material.dart';

class MyWidget extends StatelessWidget {
  @override
  Widget build(BuildContext context) {
    return Container();
  }
}
"#;
        let mut registry = LanguageRegistry::new();
        let tree = registry.parse(Language::Dart, source).unwrap();
        let extractor = AstExtractor::new(Language::Dart, "widget.dart", source);
        let (table, units, _) = extractor.extract(&tree);
        assert!(!table.imports.is_empty());
        assert!(!units.is_empty() || !table.symbols.is_empty());
    }
}
