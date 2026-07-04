use coderadar_core::{Issue, IssueCategory, IssueId, Location, ParsedFile, SymbolKind};
use std::collections::{HashMap, HashSet, VecDeque};
use tracing::info;

/// Options for dead code analysis.
#[derive(Debug, Clone)]
pub struct DeadCodeOptions {
    /// Treat test files and test symbols as entry points.
    pub include_tests: bool,
    /// Minimum lines for a function to be reported as dead.
    pub min_lines: u32,
    /// Analyze unused imports.
    pub check_unused_imports: bool,
}

impl Default for DeadCodeOptions {
    fn default() -> Self {
        Self {
            include_tests: true,
            min_lines: 1,
            check_unused_imports: true,
        }
    }
}

/// Result of reachability analysis across a repository.
#[derive(Debug, Clone)]
pub struct ReachabilityResult {
    pub entry_points: Vec<String>,
    pub reachable: HashSet<String>,
    pub total_symbols: usize,
}

/// Indexed symbol with qualified ID for cross-file analysis.
#[derive(Debug, Clone)]
struct IndexedSymbol {
    id: String,
    file_path: String,
    name: String,
    kind: SymbolKind,
    location: Location,
    modifiers: Vec<String>,
    annotations: Vec<String>,
    signature: Option<String>,
    line_count: u32,
}

/// Dead code analyzer using repository-wide call-graph reachability.
pub struct DeadCodeAnalyzer {
    options: DeadCodeOptions,
}

impl DeadCodeAnalyzer {
    pub fn new() -> Self {
        Self {
            options: DeadCodeOptions::default(),
        }
    }

    pub fn with_options(options: DeadCodeOptions) -> Self {
        Self { options }
    }

    /// Analyze parsed files and return dead code issues.
    pub fn analyze(&self, files: &[ParsedFile]) -> Vec<Issue> {
        let start = std::time::Instant::now();
        let mut issues = Vec::new();

        let symbols = self.index_symbols(files);

        if !symbols.is_empty() {
            let name_index = build_name_index(&symbols);
            let call_graph = self.build_global_call_graph(files, &symbols, &name_index);
            let reachability = self.compute_reachability(files, &symbols, &call_graph);

            for symbol in &symbols {
                if !is_analyzable_kind(symbol.kind) {
                    continue;
                }
                if reachability.reachable.contains(&symbol.id) {
                    continue;
                }
                if symbol.line_count < self.options.min_lines {
                    continue;
                }

                issues.push(self.symbol_to_issue(symbol, &reachability));
            }

            info!(
                dead_symbols = issues.len(),
                entry_points = reachability.entry_points.len(),
                reachable = reachability.reachable.len(),
                duration_ms = start.elapsed().as_millis(),
                "dead code reachability analysis complete"
            );
        }

        if self.options.check_unused_imports {
            issues.extend(self.find_unused_imports(files));
        }

        info!(
            total_issues = issues.len(),
            duration_ms = start.elapsed().as_millis(),
            "dead code analysis complete"
        );

        issues
    }

    /// Compute reachability from entry points (exposed for testing/reporting).
    pub fn compute_reachability_for_files(&self, files: &[ParsedFile]) -> ReachabilityResult {
        let symbols = self.index_symbols(files);
        let name_index = build_name_index(&symbols);
        let call_graph = self.build_global_call_graph(files, &symbols, &name_index);
        self.compute_reachability(files, &symbols, &call_graph)
    }

    fn index_symbols(&self, files: &[ParsedFile]) -> Vec<IndexedSymbol> {
        let mut symbols = Vec::new();

        for file in files {
            let is_test_file = is_test_path(&file.path);

            for symbol in &file.symbol_table.symbols {
                if !is_analyzable_kind(symbol.kind) {
                    continue;
                }
                if is_test_file && !self.options.include_tests {
                    continue;
                }

                let line_count = symbol.location.range.span_lines();
                symbols.push(IndexedSymbol {
                    id: symbol_id(&file.path, &symbol.name),
                    file_path: file.path.clone(),
                    name: symbol.name.clone(),
                    kind: symbol.kind,
                    location: symbol.location.clone(),
                    modifiers: symbol.modifiers.clone(),
                    annotations: symbol.annotations.clone(),
                    signature: symbol.signature.clone(),
                    line_count,
                });
            }

            // Also index extracted units that may not be in symbol_table
            for unit in &file.extracted_units {
                if !is_analyzable_kind(unit.kind) {
                    continue;
                }
                let id = symbol_id(&file.path, &unit.name);
                if symbols.iter().any(|s| s.id == id) {
                    continue;
                }
                symbols.push(IndexedSymbol {
                    id,
                    file_path: file.path.clone(),
                    name: unit.name.clone(),
                    kind: unit.kind,
                    location: unit.location.clone(),
                    modifiers: Vec::new(),
                    annotations: Vec::new(),
                    signature: None,
                    line_count: unit.line_count,
                });
            }
        }

        symbols
    }

    fn build_global_call_graph(
        &self,
        files: &[ParsedFile],
        symbols: &[IndexedSymbol],
        name_index: &HashMap<String, Vec<String>>,
    ) -> HashMap<String, HashSet<String>> {
        let mut graph: HashMap<String, HashSet<String>> = HashMap::new();
        let file_map: HashMap<&str, &ParsedFile> =
            files.iter().map(|f| (f.path.as_str(), f)).collect();

        for file in files {
            let file_symbols: HashSet<&str> = symbols
                .iter()
                .filter(|s| s.file_path == file.path)
                .map(|s| s.name.as_str())
                .collect();

            for (caller_name, callees) in &file.call_graph.edges {
                if !file_symbols.contains(caller_name.as_str()) {
                    continue;
                }
                let caller_id = symbol_id(&file.path, caller_name);

                for callee_name in callees {
                    let resolved =
                        resolve_callees(&file.path, callee_name, file, &file_map, name_index);
                    for callee_id in resolved {
                        graph
                            .entry(caller_id.clone())
                            .or_default()
                            .insert(callee_id);
                    }
                }
            }
        }

        graph
    }

    fn compute_reachability(
        &self,
        files: &[ParsedFile],
        symbols: &[IndexedSymbol],
        call_graph: &HashMap<String, HashSet<String>>,
    ) -> ReachabilityResult {
        let mut entry_points = Vec::new();
        let mut reachable = HashSet::new();

        for symbol in symbols {
            if is_entry_point(symbol, files) {
                entry_points.push(symbol.id.clone());
            }
        }

        // Symbols referenced from other files via dependency edges are considered live API
        // when they are public/exported.
        for symbol in symbols {
            if is_public_api(symbol) {
                entry_points.push(symbol.id.clone());
            }
        }

        entry_points.sort();
        entry_points.dedup();

        let mut queue: VecDeque<String> = entry_points.iter().cloned().collect();
        while let Some(current) = queue.pop_front() {
            if !reachable.insert(current.clone()) {
                continue;
            }
            if let Some(callees) = call_graph.get(&current) {
                for callee in callees {
                    if !reachable.contains(callee) {
                        queue.push_back(callee.clone());
                    }
                }
            }
        }

        ReachabilityResult {
            entry_points,
            reachable,
            total_symbols: symbols.len(),
        }
    }

    fn find_unused_imports(&self, files: &[ParsedFile]) -> Vec<Issue> {
        let mut issues = Vec::new();

        for file in files {
            for import in &file.symbol_table.imports {
                if import.is_export {
                    continue;
                }

                let identifiers = extract_import_identifiers(&import.path);
                let mut any_used = false;

                for ident in &identifiers {
                    if import_identifier_used(&file.content, ident) {
                        any_used = true;
                        break;
                    }
                }

                if !any_used && !identifiers.is_empty() {
                    issues.push(Issue {
                        id: IssueId::new(),
                        category: IssueCategory::UnusedImport,
                        severity: coderadar_core::Severity::Low,
                        title: format!("Unused import: {}", import.path),
                        message: format!(
                            "Import '{}' is not referenced in {}",
                            import.path, file.path
                        ),
                        location: import.location.clone(),
                        rule_id: "coderadar/dead-code/unused-import".to_string(),
                        confidence: 0.85,
                        suggestion: Some("Remove the unused import".to_string()),
                        code_example: None,
                        related_locations: Vec::new(),
                        metadata: serde_json::json!({
                            "import_path": import.path,
                            "identifiers": identifiers,
                        }),
                    });
                }
            }
        }

        issues
    }

    fn symbol_to_issue(&self, symbol: &IndexedSymbol, reachability: &ReachabilityResult) -> Issue {
        let kind_label = format!("{:?}", symbol.kind).to_lowercase();
        Issue {
            id: IssueId::new(),
            category: IssueCategory::DeadCode,
            severity: if symbol.line_count > 30 {
                coderadar_core::Severity::Medium
            } else {
                coderadar_core::Severity::Low
            },
            title: format!("Unreachable {kind_label}: {}", symbol.name),
            message: format!(
                "'{}' in {} is not reachable from any entry point ({} entry points, {} reachable symbols)",
                symbol.name,
                symbol.file_path,
                reachability.entry_points.len(),
                reachability.reachable.len()
            ),
            location: symbol.location.clone(),
            rule_id: format!("coderadar/dead-code/unreachable-{kind_label}"),
            confidence: 0.8,
            suggestion: Some(format!(
                "Remove '{}' or connect it to the call graph via an entry point",
                symbol.name
            )),
            code_example: None,
            related_locations: Vec::new(),
            metadata: serde_json::json!({
                "symbol_id": symbol.id,
                "kind": kind_label,
                "line_count": symbol.line_count,
            }),
        }
    }
}

impl Default for DeadCodeAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

fn symbol_id(file: &str, name: &str) -> String {
    format!("{file}::{name}")
}

fn build_name_index(symbols: &[IndexedSymbol]) -> HashMap<String, Vec<String>> {
    let mut index: HashMap<String, Vec<String>> = HashMap::new();
    for symbol in symbols {
        index
            .entry(symbol.name.clone())
            .or_default()
            .push(symbol.id.clone());
    }
    index
}

fn is_analyzable_kind(kind: SymbolKind) -> bool {
    matches!(
        kind,
        SymbolKind::Function
            | SymbolKind::Method
            | SymbolKind::Class
            | SymbolKind::Struct
            | SymbolKind::Widget
            | SymbolKind::Extension
            | SymbolKind::Bloc
            | SymbolKind::Cubit
            | SymbolKind::Provider
            | SymbolKind::Repository
            | SymbolKind::UseCase
            | SymbolKind::Hook
    )
}

fn is_test_path(path: &str) -> bool {
    let lower = path.to_lowercase();
    lower.contains("/test/")
        || lower.contains("/tests/")
        || lower.contains("/__tests__/")
        || lower.ends_with("_test.rs")
        || lower.ends_with("_test.go")
        || lower.ends_with("_test.dart")
        || lower.ends_with(".test.ts")
        || lower.ends_with(".spec.ts")
}

fn is_entry_point(symbol: &IndexedSymbol, files: &[ParsedFile]) -> bool {
    let name_lower = symbol.name.to_lowercase();

    // Universal entry point names
    if matches!(
        name_lower.as_str(),
        "main" | "runapp" | "setup" | "teardown" | "setupall" | "teardownall"
    ) {
        return true;
    }

    if symbol.name.starts_with("test_")
        || symbol.name.starts_with("test") && name_lower.contains("test")
    {
        return true;
    }

    // Test annotations
    for ann in &symbol.annotations {
        let ann_lower = ann.to_lowercase();
        if ann_lower.contains("@test")
            || ann_lower.contains("#[test]")
            || ann_lower.contains("@testwidget")
            || ann_lower.contains("@generate")
        {
            return true;
        }
    }

    // Flutter widget build methods are framework entry points
    if symbol.kind == SymbolKind::Method && symbol.name == "build" {
        return true;
    }

    // Rust main is already covered; initState/dispose for Flutter state
    if matches!(
        symbol.name.as_str(),
        "initState" | "dispose" | "createState"
    ) {
        return true;
    }

    // Public API from signature (Rust trait impl methods)
    if symbol
        .signature
        .as_deref()
        .is_some_and(|s| s.contains("pub ") || s.contains("pub("))
    {
        return true;
    }

    // Trait implementation methods (async_trait, etc.)
    if let Some(file) = files.iter().find(|f| f.path == symbol.file_path) {
        if file.content.contains("#[async_trait]")
            && matches!(symbol.kind, SymbolKind::Method | SymbolKind::Function)
        {
            return true;
        }
        if file.content.contains("#[tokio::main]") && symbol.name == "main" {
            return true;
        }
    }

    false
}

fn is_public_api(symbol: &IndexedSymbol) -> bool {
    symbol.modifiers.iter().any(|m| {
        matches!(
            m.as_str(),
            "pub" | "public" | "export" | "open" | "override"
        )
    })
}

fn resolve_callees(
    file_path: &str,
    callee_name: &str,
    file: &ParsedFile,
    file_map: &HashMap<&str, &ParsedFile>,
    name_index: &HashMap<String, Vec<String>>,
) -> Vec<String> {
    let mut resolved = Vec::new();

    // 1. Same-file resolution (highest confidence)
    if let Some(ids) = name_index.get(callee_name) {
        for id in ids {
            if id.starts_with(&format!("{file_path}::")) {
                resolved.push(id.clone());
            }
        }
    }

    if !resolved.is_empty() {
        return resolved;
    }

    // 2. Resolve via import dependency graph
    let imported_files = resolve_imported_files(file, file_map);
    if let Some(ids) = name_index.get(callee_name) {
        for id in ids {
            let target_file = id.split("::").next().unwrap_or("");
            if imported_files.contains(target_file) {
                resolved.push(id.clone());
            }
        }
    }

    resolved
}

fn resolve_imported_files(
    file: &ParsedFile,
    file_map: &HashMap<&str, &ParsedFile>,
) -> HashSet<String> {
    let mut imported = HashSet::new();

    for dep in file
        .dependency_graph
        .edges
        .get(&file.path)
        .into_iter()
        .flatten()
    {
        for candidate in file_map.keys() {
            if path_matches_import(candidate, dep) {
                imported.insert((*candidate).to_string());
            }
        }
    }

    for import in &file.symbol_table.imports {
        for candidate in file_map.keys() {
            if path_matches_import(candidate, &import.path) {
                imported.insert((*candidate).to_string());
            }
        }
    }

    imported
}

fn path_matches_import(file_path: &str, import_path: &str) -> bool {
    let file_lower = file_path.to_lowercase();
    let import_lower = import_path.to_lowercase();

    // Strip quotes and common prefixes
    let import_clean = import_lower
        .trim_matches(|c| c == '"' || c == '\'')
        .trim_start_matches("package:")
        .trim_start_matches("import ")
        .trim_start_matches("from ")
        .trim();

    if import_clean.is_empty() {
        return false;
    }

    // Direct suffix match: import "utils/helper" -> src/utils/helper.rs
    if file_lower.ends_with(&import_clean.replace('.', "/"))
        || file_lower.contains(&import_clean.replace('.', "/"))
    {
        return true;
    }

    // Match by filename: import helper.dart
    if let Some(filename) = import_clean.rsplit('/').next() {
        if file_lower.ends_with(filename) {
            return true;
        }
        // Dart: model.dart from package:app/model.dart
        let base = filename.trim_end_matches(".dart").trim_end_matches(".rs");
        if file_lower.contains(base) && !base.is_empty() {
            return true;
        }
    }

    false
}

fn extract_import_identifiers(import_path: &str) -> Vec<String> {
    let path = import_path.trim().trim_end_matches(';');

    // Handle `import 'x' as y` / `use foo as bar`
    if let Some(as_pos) = path.to_lowercase().find(" as ") {
        let alias = path[as_pos + 4..].trim().trim_matches(';');
        if !alias.is_empty() {
            return vec![alias.to_string()];
        }
    }

    // Handle `from module import name`
    if path.contains("import ") {
        let parts: Vec<&str> = path.split("import ").collect();
        if let Some(names) = parts.last() {
            return names
                .split(',')
                .map(|s| s.trim().trim_matches(';').to_string())
                .filter(|s| !s.is_empty() && s != "*")
                .collect();
        }
    }

    // Rust-style path: use crate::foo::bar -> bar
    if path.contains("::") {
        let last = path.rsplit("::").next().unwrap_or(path);
        return vec![last.to_string()];
    }

    // Default: filename stem (before extension)
    let filename = path.rsplit('/').next().unwrap_or(path);
    let stem = filename
        .rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(filename);

    if stem.is_empty() {
        Vec::new()
    } else {
        vec![stem.to_string()]
    }
}

fn import_identifier_used(content: &str, ident: &str) -> bool {
    if ident.is_empty() {
        return true;
    }

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("import ")
            || trimmed.starts_with("use ")
            || trimmed.starts_with("from ")
            || trimmed.starts_with("export ")
        {
            continue;
        }
        if contains_identifier(trimmed, ident) {
            return true;
        }
    }

    false
}

/// Match whole identifiers, not substrings (e.g. `module` inside `unused_module`).
fn contains_identifier(line: &str, ident: &str) -> bool {
    let mut rest = line;
    while let Some(pos) = rest.find(ident) {
        let before_ok = pos == 0 || !rest.as_bytes()[pos - 1].is_ascii_alphanumeric();
        let after_pos = pos + ident.len();
        let after_ok =
            after_pos >= rest.len() || !rest.as_bytes()[after_pos].is_ascii_alphanumeric();
        if before_ok && after_ok {
            return true;
        }
        rest = &rest[after_pos.max(pos + 1)..];
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use coderadar_core::{
        CallGraph, DependencyGraph, ImportInfo, Language, Position, Range, Span, Symbol,
        SymbolTable,
    };

    fn make_symbol(name: &str, kind: SymbolKind) -> Symbol {
        Symbol {
            name: name.to_string(),
            kind,
            location: Location::new(
                "a.rs",
                Range::new(Position::new(0, 0), Position::new(10, 0)),
            ),
            span: Span::new(0, 100),
            parent: None,
            modifiers: Vec::new(),
            annotations: Vec::new(),
            signature: None,
            body_hash: None,
            normalized_body: None,
        }
    }

    fn make_file(
        path: &str,
        symbols: Vec<Symbol>,
        call_graph: CallGraph,
        imports: Vec<ImportInfo>,
    ) -> ParsedFile {
        ParsedFile {
            path: path.to_string(),
            language: Language::Rust,
            content: String::new(),
            content_hash: String::new(),
            line_count: 100,
            byte_size: 1000,
            symbol_table: SymbolTable {
                symbols,
                imports,
                exports: Vec::new(),
            },
            extracted_units: Vec::new(),
            call_graph,
            dependency_graph: DependencyGraph::default(),
            parse_errors: Vec::new(),
        }
    }

    #[test]
    fn marks_unreachable_functions_from_entry_point() {
        let mut cg = CallGraph::default();
        cg.add_call("main", "used_fn");
        // dead_fn is never called

        let file = make_file(
            "main.rs",
            vec![
                make_symbol("main", SymbolKind::Function),
                make_symbol("used_fn", SymbolKind::Function),
                make_symbol("dead_fn", SymbolKind::Function),
            ],
            cg,
            Vec::new(),
        );

        let analyzer = DeadCodeAnalyzer::new();
        let issues = analyzer.analyze(&[file]);

        let dead: Vec<_> = issues
            .iter()
            .filter(|i| i.category == IssueCategory::DeadCode)
            .collect();
        assert_eq!(dead.len(), 1);
        assert!(dead[0].title.contains("dead_fn"));
    }

    #[test]
    fn reachability_follows_transitive_calls() {
        let mut cg = CallGraph::default();
        cg.add_call("main", "a");
        cg.add_call("a", "b");

        let file = make_file(
            "main.rs",
            vec![
                make_symbol("main", SymbolKind::Function),
                make_symbol("a", SymbolKind::Function),
                make_symbol("b", SymbolKind::Function),
                make_symbol("orphan", SymbolKind::Function),
            ],
            cg,
            Vec::new(),
        );

        let analyzer = DeadCodeAnalyzer::new();
        let result = analyzer.compute_reachability_for_files(&[file]);

        assert!(result.reachable.contains(&symbol_id("main.rs", "main")));
        assert!(result.reachable.contains(&symbol_id("main.rs", "a")));
        assert!(result.reachable.contains(&symbol_id("main.rs", "b")));
        assert!(!result.reachable.contains(&symbol_id("main.rs", "orphan")));
    }

    #[test]
    fn public_symbols_are_entry_points() {
        let mut sym = make_symbol("public_api", SymbolKind::Function);
        sym.modifiers.push("pub".to_string());

        let file = make_file("lib.rs", vec![sym], CallGraph::default(), Vec::new());

        let analyzer = DeadCodeAnalyzer::new();
        let result = analyzer.compute_reachability_for_files(&[file]);

        assert!(result
            .reachable
            .contains(&symbol_id("lib.rs", "public_api")));
    }

    #[test]
    fn detects_unused_imports() {
        let import = ImportInfo {
            path: "unused_module".to_string(),
            alias: None,
            is_export: false,
            location: Location::new(
                "main.rs",
                Range::new(Position::new(0, 0), Position::new(0, 20)),
            ),
        };

        let mut file = make_file("main.rs", vec![], CallGraph::default(), vec![import]);
        file.content = "use unused_module;\nfn main() {}".to_string();

        let analyzer = DeadCodeAnalyzer::with_options(DeadCodeOptions {
            check_unused_imports: true,
            ..Default::default()
        });
        let issues = analyzer.analyze(&[file]);

        assert!(issues
            .iter()
            .any(|i| i.category == IssueCategory::UnusedImport));
    }

    #[test]
    fn cross_file_call_makes_callee_reachable() {
        let mut caller_cg = CallGraph::default();
        caller_cg.add_call("main", "helper");

        let caller = make_file(
            "src/main.rs",
            vec![make_symbol("main", SymbolKind::Function)],
            caller_cg,
            vec![ImportInfo {
                path: "helper.rs".to_string(),
                alias: None,
                is_export: false,
                location: Location::new(
                    "src/main.rs",
                    Range::new(Position::new(0, 0), Position::new(0, 10)),
                ),
            }],
        );

        let callee = make_file(
            "src/helper.rs",
            vec![make_symbol("helper", SymbolKind::Function)],
            CallGraph::default(),
            Vec::new(),
        );

        let analyzer = DeadCodeAnalyzer::new();
        let result = analyzer.compute_reachability_for_files(&[caller, callee]);

        assert!(result
            .reachable
            .contains(&symbol_id("src/helper.rs", "helper")));
    }
}
