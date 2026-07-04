//! Normalizes source code for structural duplicate detection.
//! Strips variable names, literals, comments, and formatting differences.

/// Normalize source code for structural comparison.
pub fn normalize_source(source: &str, language: coderadar_core::Language) -> String {
    let mut result = String::with_capacity(source.len());
    let chars: Vec<char> = source.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];

        // Skip single-line comments
        if is_single_line_comment_start(language, &chars, i) {
            while i < chars.len() && chars[i] != '\n' {
                result.push(' ');
                i += 1;
            }
            continue;
        }

        // Skip multi-line comments
        if is_multi_line_comment_start(language, &chars, i) {
            result.push(' ');
            i += 2;
            while i < chars.len() {
                if is_multi_line_comment_end(language, &chars, i) {
                    result.push(' ');
                    i += 2;
                    break;
                }
                result.push(' ');
                i += 1;
            }
            continue;
        }

        // Skip string literals
        if c == '"' || c == '\'' || c == '`' || c == 'r' && peek(&chars, i + 1) == Some('#') {
            if c == 'r' && peek(&chars, i + 1) == Some('#') {
                // Rust raw string
                let (end, _) = skip_rust_raw_string(&chars, i);
                for _ in i..end {
                    result.push('L');
                }
                i = end;
                continue;
            }
            let quote = c;
            result.push('L');
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' {
                    i += 2;
                    continue;
                }
                if chars[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }

        // Normalize numbers
        if c.is_ascii_digit()
            || (c == '.' && peek(&chars, i + 1).is_some_and(|n| n.is_ascii_digit()))
        {
            while i < chars.len()
                && (chars[i].is_ascii_digit()
                    || chars[i] == '.'
                    || chars[i] == 'x'
                    || chars[i] == 'e'
                    || chars[i] == 'E'
                    || chars[i] == '+'
                    || chars[i] == '-'
                    || chars[i] == '_')
            {
                i += 1;
            }
            result.push('N');
            continue;
        }

        // Normalize identifiers (keep keywords, replace names with VAR)
        if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let ident: String = chars[start..i].iter().collect();
            if is_keyword(language, &ident) {
                result.push_str(&ident);
            } else {
                result.push_str("VAR");
            }
            continue;
        }

        // Collapse whitespace
        if c.is_whitespace() {
            if !result.ends_with(' ') {
                result.push(' ');
            }
            i += 1;
            continue;
        }

        result.push(c);
        i += 1;
    }

    result.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Compute structural hash from normalized source.
pub fn structural_hash(normalized: &str) -> String {
    blake3::hash(normalized.as_bytes()).to_hex().to_string()
}

fn peek(chars: &[char], idx: usize) -> Option<char> {
    chars.get(idx).copied()
}

fn is_single_line_comment_start(
    language: coderadar_core::Language,
    chars: &[char],
    i: usize,
) -> bool {
    match language {
        coderadar_core::Language::Python => peek(chars, i) == Some('#'),
        coderadar_core::Language::Rust
        | coderadar_core::Language::Java
        | coderadar_core::Language::Kotlin
        | coderadar_core::Language::Swift
        | coderadar_core::Language::Go
        | coderadar_core::Language::Dart => {
            peek(chars, i) == Some('/') && peek(chars, i + 1) == Some('/')
        }
        coderadar_core::Language::JavaScript | coderadar_core::Language::TypeScript => {
            peek(chars, i) == Some('/') && peek(chars, i + 1) == Some('/')
        }
    }
}

fn is_multi_line_comment_start(
    _language: coderadar_core::Language,
    chars: &[char],
    i: usize,
) -> bool {
    peek(chars, i) == Some('/') && peek(chars, i + 1) == Some('*')
}

fn is_multi_line_comment_end(
    _language: coderadar_core::Language,
    chars: &[char],
    i: usize,
) -> bool {
    peek(chars, i) == Some('*') && peek(chars, i + 1) == Some('/')
}

fn skip_rust_raw_string(chars: &[char], start: usize) -> (usize, bool) {
    let mut i = start + 1;
    let mut hashes = 0;
    while peek(chars, i) == Some('#') {
        hashes += 1;
        i += 1;
    }
    if peek(chars, i) != Some('"') {
        return (start + 1, false);
    }
    i += 1;
    while i < chars.len() {
        if peek(chars, i) == Some('"') {
            let mut end_hashes = 0;
            let mut j = i + 1;
            while end_hashes < hashes && peek(chars, j) == Some('#') {
                end_hashes += 1;
                j += 1;
            }
            if end_hashes == hashes {
                return (j, true);
            }
        }
        i += 1;
    }
    (chars.len(), false)
}

fn is_keyword(language: coderadar_core::Language, ident: &str) -> bool {
    let keywords: &[&str] = match language {
        coderadar_core::Language::Rust => &[
            "fn", "let", "mut", "const", "if", "else", "match", "for", "while", "loop", "return",
            "struct", "enum", "impl", "trait", "pub", "use", "mod", "self", "Self", "true",
            "false", "async", "await", "move", "ref", "where", "type", "dyn", "unsafe", "extern",
            "crate", "super", "in", "box", "break", "continue", "as", "static",
        ],
        coderadar_core::Language::Python => &[
            "def", "class", "if", "elif", "else", "for", "while", "return", "import", "from", "as",
            "with", "try", "except", "finally", "raise", "pass", "break", "continue", "and", "or",
            "not", "in", "is", "lambda", "yield", "async", "await", "True", "False", "None",
        ],
        coderadar_core::Language::Dart => &[
            "void",
            "int",
            "double",
            "String",
            "bool",
            "var",
            "final",
            "const",
            "class",
            "extends",
            "implements",
            "with",
            "mixin",
            "enum",
            "if",
            "else",
            "for",
            "while",
            "do",
            "switch",
            "case",
            "break",
            "continue",
            "return",
            "import",
            "export",
            "library",
            "part",
            "async",
            "await",
            "yield",
            "true",
            "false",
            "null",
            "new",
            "this",
            "super",
            "static",
            "abstract",
            "required",
            "late",
            "factory",
            "get",
            "set",
            "operator",
            "typedef",
            "on",
            "show",
            "hide",
            "Widget",
            "StatelessWidget",
            "StatefulWidget",
            "BuildContext",
            "override",
        ],
        coderadar_core::Language::JavaScript | coderadar_core::Language::TypeScript => &[
            "function",
            "const",
            "let",
            "var",
            "if",
            "else",
            "for",
            "while",
            "do",
            "switch",
            "case",
            "break",
            "continue",
            "return",
            "import",
            "export",
            "from",
            "class",
            "extends",
            "new",
            "this",
            "super",
            "async",
            "await",
            "try",
            "catch",
            "finally",
            "throw",
            "typeof",
            "instanceof",
            "true",
            "false",
            "null",
            "undefined",
            "void",
            "of",
            "in",
            "yield",
        ],
        coderadar_core::Language::Java => &[
            "public",
            "private",
            "protected",
            "class",
            "interface",
            "enum",
            "extends",
            "implements",
            "if",
            "else",
            "for",
            "while",
            "do",
            "switch",
            "case",
            "break",
            "continue",
            "return",
            "import",
            "package",
            "new",
            "this",
            "super",
            "static",
            "final",
            "void",
            "int",
            "boolean",
            "true",
            "false",
            "null",
            "try",
            "catch",
            "finally",
            "throw",
            "throws",
        ],
        coderadar_core::Language::Kotlin => &[
            "fun",
            "val",
            "var",
            "class",
            "interface",
            "object",
            "if",
            "else",
            "when",
            "for",
            "while",
            "return",
            "import",
            "package",
            "true",
            "false",
            "null",
            "is",
            "in",
            "as",
            "try",
            "catch",
            "finally",
            "throw",
            "data",
            "sealed",
            "enum",
            "override",
            "open",
            "abstract",
            "companion",
        ],
        coderadar_core::Language::Swift => &[
            "func",
            "var",
            "let",
            "class",
            "struct",
            "enum",
            "protocol",
            "extension",
            "if",
            "else",
            "for",
            "while",
            "return",
            "import",
            "true",
            "false",
            "nil",
            "self",
            "super",
            "init",
            "deinit",
            "guard",
            "switch",
            "case",
            "break",
            "continue",
            "throw",
            "try",
            "catch",
            "public",
            "private",
            "internal",
            "open",
            "override",
            "mutating",
            "static",
        ],
        coderadar_core::Language::Go => &[
            "func",
            "var",
            "const",
            "type",
            "struct",
            "interface",
            "if",
            "else",
            "for",
            "range",
            "return",
            "import",
            "package",
            "true",
            "false",
            "nil",
            "switch",
            "case",
            "default",
            "break",
            "continue",
            "go",
            "defer",
            "select",
            "chan",
            "map",
        ],
    };
    keywords.contains(&ident)
}

#[cfg(test)]
mod tests {
    use super::*;
    use coderadar_core::Language;

    #[test]
    fn normalizes_variable_names() {
        let a = "fn foo(x: i32) -> i32 { x + 1 }";
        let b = "fn bar(y: i32) -> i32 { y + 1 }";
        let na = normalize_source(a, Language::Rust);
        let nb = normalize_source(b, Language::Rust);
        assert_eq!(na, nb);
    }

    #[test]
    fn normalizes_literals() {
        let a = "return 42;";
        let b = "return 99;";
        let na = normalize_source(a, Language::JavaScript);
        let nb = normalize_source(b, Language::JavaScript);
        assert_eq!(na, nb);
    }

    #[test]
    fn structural_hash_is_deterministic() {
        let normalized = "fn VAR ( VAR : VAR ) -> VAR { VAR + N }";
        let h1 = structural_hash(normalized);
        let h2 = structural_hash(normalized);
        assert_eq!(h1, h2);
    }

    #[test]
    fn different_structure_different_hash() {
        let a = structural_hash(&normalize_source("fn a() { return 1; }", Language::Rust));
        let b = structural_hash(&normalize_source(
            "fn a() { return 1; return 2; }",
            Language::Rust,
        ));
        assert_ne!(a, b);
    }
}
