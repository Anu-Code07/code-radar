use coderadar_core::Language;
use tree_sitter::Language as TsLanguage;

/// Get tree-sitter language grammar for a supported language.
pub fn get_tree_sitter_language(language: Language) -> Option<TsLanguage> {
    match language {
        Language::Rust => Some(tree_sitter_rust::LANGUAGE.into()),
        Language::Python => Some(tree_sitter_python::LANGUAGE.into()),
        Language::JavaScript => Some(tree_sitter_javascript::LANGUAGE.into()),
        Language::TypeScript => Some(tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()),
        Language::Java => Some(tree_sitter_java::LANGUAGE.into()),
        Language::Go => Some(tree_sitter_go::LANGUAGE.into()),
        Language::Swift => Some(tree_sitter_swift::LANGUAGE.into()),
        Language::Kotlin => Some(tree_sitter_kotlin_ng::LANGUAGE.into()),
        Language::Dart => Some(tree_sitter_dart_orchard::LANGUAGE.into()),
    }
}

/// Node types that represent extractable code units per language.
pub fn extractable_node_types(language: Language) -> &'static [&'static str] {
    match language {
        Language::Rust => &[
            "function_item",
            "impl_item",
            "struct_item",
            "enum_item",
            "trait_item",
            "mod_item",
        ],
        Language::Python => &[
            "function_definition",
            "class_definition",
            "decorated_definition",
        ],
        Language::JavaScript | Language::TypeScript => &[
            "function_declaration",
            "function_expression",
            "arrow_function",
            "method_definition",
            "class_declaration",
            "interface_declaration",
        ],
        Language::Java => &[
            "method_declaration",
            "class_declaration",
            "interface_declaration",
            "enum_declaration",
        ],
        Language::Kotlin => &[
            "function_declaration",
            "class_declaration",
            "object_declaration",
            "property_declaration",
        ],
        Language::Swift => &[
            "function_declaration",
            "class_declaration",
            "struct_declaration",
            "enum_declaration",
            "extension_declaration",
        ],
        Language::Go => &[
            "function_declaration",
            "method_declaration",
            "type_declaration",
        ],
        Language::Dart => &[
            "function_signature",
            "function_body",
            "method_signature",
            "class_definition",
            "mixin_declaration",
            "extension_declaration",
            "enum_declaration",
        ],
    }
}

/// Node types for import/export statements.
pub fn import_node_types(language: Language) -> &'static [&'static str] {
    match language {
        Language::Rust => &["use_declaration", "extern_crate_declaration"],
        Language::Python => &["import_statement", "import_from_statement"],
        Language::JavaScript | Language::TypeScript => &["import_statement", "export_statement"],
        Language::Java => &["import_declaration"],
        Language::Kotlin => &["import_header"],
        Language::Swift => &["import_declaration"],
        Language::Go => &["import_declaration", "import_spec"],
        Language::Dart => &["import_or_export", "library_import", "part_directive"],
    }
}

/// Map tree-sitter node type to SymbolKind.
pub fn node_type_to_symbol_kind(language: Language, node_type: &str) -> coderadar_core::SymbolKind {
    use coderadar_core::SymbolKind;

    match (language, node_type) {
        (
            _,
            "function_item"
            | "function_definition"
            | "function_declaration"
            | "function_expression"
            | "arrow_function"
            | "function_signature"
            | "function_body",
        ) => SymbolKind::Function,
        (_, "method_definition" | "method_declaration" | "method_signature") => SymbolKind::Method,
        (_, "class_declaration" | "class_definition" | "class_item") => SymbolKind::Class,
        (_, "struct_item" | "struct_declaration") => SymbolKind::Struct,
        (_, "enum_item" | "enum_declaration") => SymbolKind::Enum,
        (_, "interface_declaration" | "trait_item") => SymbolKind::Interface,
        (_, "impl_item") => SymbolKind::Trait,
        (_, "extension_declaration") => SymbolKind::Extension,
        (Language::Dart, _) if node_type.contains("Widget") => SymbolKind::Widget,
        (
            _,
            "use_declaration"
            | "import_statement"
            | "import_from_statement"
            | "import_declaration"
            | "import_header"
            | "import_or_export"
            | "library_import",
        ) => SymbolKind::Import,
        (_, "export_statement") => SymbolKind::Export,
        (_, "mod_item" | "object_declaration") => SymbolKind::Module,
        _ => SymbolKind::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::LanguageRegistry;

    #[test]
    fn all_languages_have_grammars_or_are_unsupported() {
        let registry = LanguageRegistry::new();
        let supported = registry.supported_languages();
        // At least core languages must be supported
        assert!(supported.contains(&Language::Rust));
        assert!(supported.contains(&Language::Python));
        assert!(supported.contains(&Language::Dart));
    }
}
