use crate::languages::get_tree_sitter_language;
use coderadar_core::Language;
use std::collections::{HashMap, HashSet};
use tree_sitter::{Language as TsLanguage, Parser};
use tracing::debug;

/// Registry of tree-sitter parsers per language.
pub struct LanguageRegistry {
    parsers: HashMap<Language, Parser>,
    unsupported: HashSet<Language>,
}

impl LanguageRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            parsers: HashMap::new(),
            unsupported: HashSet::new(),
        };
        registry.register_all();
        registry
    }

    fn register_all(&mut self) {
        for lang in Language::all() {
            if let Some(ts_lang) = get_tree_sitter_language(*lang) {
                self.register(*lang, ts_lang);
            }
        }
    }

    fn register(&mut self, language: Language, ts_language: TsLanguage) {
        let mut parser = Parser::new();
        if let Err(e) = parser.set_language(&ts_language) {
            debug!(language = %language, error = ?e, "language grammar incompatible with tree-sitter version");
            self.unsupported.insert(language);
            return;
        }
        self.parsers.insert(language, parser);
    }

    pub fn parse(&mut self, language: Language, source: &str) -> Option<tree_sitter::Tree> {
        let parser = self.parsers.get_mut(&language)?;
        parser.parse(source, None)
    }

    pub fn supports(&self, language: Language) -> bool {
        self.parsers.contains_key(&language)
    }

    pub fn unsupported_languages(&self) -> Vec<Language> {
        self.unsupported.iter().copied().collect()
    }

    pub fn supported_languages(&self) -> Vec<Language> {
        self.parsers.keys().copied().collect()
    }
}

impl Default for LanguageRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rust_code() {
        let mut registry = LanguageRegistry::new();
        let source = "fn hello() { println!(\"world\"); }";
        let tree = registry.parse(Language::Rust, source);
        assert!(tree.is_some());
    }

    #[test]
    fn parses_dart_code() {
        let mut registry = LanguageRegistry::new();
        let source = "void main() { print('hello'); }";
        let tree = registry.parse(Language::Dart, source);
        assert!(tree.is_some());
    }
}
