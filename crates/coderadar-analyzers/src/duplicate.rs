use coderadar_core::{
    DuplicateCluster, ExtractedUnit, Issue, IssueCategory, IssueId, Location, ParsedFile, Severity,
};
use std::collections::HashMap;
use tracing::info;

/// Minimum lines for a code unit to be considered for duplicate detection.
const MIN_DUPLICATE_LINES: u32 = 3;

/// Options for duplicate detection.
#[derive(Debug, Clone)]
pub struct DuplicateOptions {
    pub min_lines: u32,
    pub min_similarity: f32,
    pub include_tests: bool,
}

impl Default for DuplicateOptions {
    fn default() -> Self {
        Self {
            min_lines: MIN_DUPLICATE_LINES,
            min_similarity: 1.0,
            include_tests: false,
        }
    }
}

/// Deterministic structural duplicate detector using normalized AST hashing.
pub struct DuplicateDetector {
    options: DuplicateOptions,
}

impl DuplicateDetector {
    pub fn new() -> Self {
        Self {
            options: DuplicateOptions::default(),
        }
    }

    pub fn with_options(options: DuplicateOptions) -> Self {
        Self { options }
    }

    /// Find duplicate code clusters across parsed files.
    pub fn find_duplicates(&self, files: &[ParsedFile]) -> Vec<DuplicateCluster> {
        let start = std::time::Instant::now();
        let mut hash_map: HashMap<String, Vec<ExtractedUnit>> = HashMap::new();

        for file in files {
            for unit in &file.extracted_units {
                if unit.line_count < self.options.min_lines {
                    continue;
                }
                hash_map
                    .entry(unit.structural_hash.clone())
                    .or_default()
                    .push(unit.clone());
            }
        }

        let clusters: Vec<DuplicateCluster> = hash_map
            .into_iter()
            .filter(|(_, units)| units.len() > 1)
            .map(|(hash, units)| DuplicateCluster {
                structural_hash: hash,
                similarity: 1.0,
                units,
                recommended_abstraction: None,
            })
            .collect();

        info!(
            clusters = clusters.len(),
            duration_ms = start.elapsed().as_millis(),
            "duplicate detection complete"
        );

        clusters
    }

    /// Convert duplicate clusters to issues.
    pub fn clusters_to_issues(&self, clusters: &[DuplicateCluster]) -> Vec<Issue> {
        let mut issues = Vec::new();

        for cluster in clusters {
            if cluster.units.len() < 2 {
                continue;
            }

            let primary = &cluster.units[0];
            let related: Vec<Location> = cluster.units[1..]
                .iter()
                .map(|u| u.location.clone())
                .collect();

            let kind_label = format!("{:?}", primary.kind).to_lowercase();
            let locations: Vec<String> = cluster
                .units
                .iter()
                .map(|u| format!("{}:{}", u.file_path, u.name))
                .collect();

            issues.push(Issue {
                id: IssueId::new(),
                category: IssueCategory::Duplicate,
                severity: if primary.line_count > 20 {
                    Severity::High
                } else if primary.line_count > 10 {
                    Severity::Medium
                } else {
                    Severity::Low
                },
                title: format!("Duplicate {kind_label}: {}", primary.name),
                message: format!(
                    "Found {} instances of structurally identical code: {}",
                    cluster.units.len(),
                    locations.join(", ")
                ),
                location: primary.location.clone(),
                rule_id: format!("coderadar/duplicate/{kind_label}"),
                confidence: 1.0,
                suggestion: Some(format!(
                    "Extract shared logic into a reusable {kind_label} to eliminate duplication"
                )),
                code_example: None,
                related_locations: related,
                metadata: serde_json::json!({
                    "structural_hash": cluster.structural_hash,
                    "instance_count": cluster.units.len(),
                    "line_count": primary.line_count,
                    "kind": kind_label,
                }),
            });
        }

        issues
    }

    /// Run duplicate detection and return issues.
    pub fn analyze(&self, files: &[ParsedFile]) -> Vec<Issue> {
        let clusters = self.find_duplicates(files);
        self.clusters_to_issues(&clusters)
    }
}

impl Default for DuplicateDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coderadar_core::{Language, Position, Range, Span, SymbolKind};

    fn make_unit(
        name: &str,
        file: &str,
        source: &str,
        hash: &str,
        lines: u32,
    ) -> ExtractedUnit {
        ExtractedUnit {
            id: format!("{file}:{name}"),
            name: name.to_string(),
            kind: SymbolKind::Function,
            language: Language::Rust,
            file_path: file.to_string(),
            location: Location::new(
                file,
                Range::new(Position::new(0, 0), Position::new(lines, 0)),
            ),
            span: Span::new(0, source.len()),
            source: source.to_string(),
            normalized_source: source.to_string(),
            structural_hash: hash.to_string(),
            line_count: lines,
        }
    }

    fn make_parsed_file(units: Vec<ExtractedUnit>) -> ParsedFile {
        ParsedFile {
            path: "test.rs".to_string(),
            language: Language::Rust,
            content: String::new(),
            content_hash: String::new(),
            line_count: 0,
            byte_size: 0,
            symbol_table: Default::default(),
            extracted_units: units,
            call_graph: Default::default(),
            dependency_graph: Default::default(),
            parse_errors: Vec::new(),
        }
    }

    #[test]
    fn detects_exact_duplicates() {
        let unit_a = make_unit("foo", "a.rs", "fn foo() { bar(); }", "hash1", 5);
        let unit_b = make_unit("bar", "b.rs", "fn bar() { bar(); }", "hash1", 5);
        let unit_c = make_unit("baz", "c.rs", "fn baz() { unique(); }", "hash2", 5);

        let files = vec![
            make_parsed_file(vec![unit_a]),
            make_parsed_file(vec![unit_b]),
            make_parsed_file(vec![unit_c]),
        ];

        let detector = DuplicateDetector::new();
        let clusters = detector.find_duplicates(&files);
        assert_eq!(clusters.len(), 1);
        assert_eq!(clusters[0].units.len(), 2);
    }

    #[test]
    fn ignores_short_fragments() {
        let unit_a = make_unit("a", "a.rs", "x", "hash1", 1);
        let unit_b = make_unit("b", "b.rs", "x", "hash1", 1);
        let files = vec![
            make_parsed_file(vec![unit_a]),
            make_parsed_file(vec![unit_b]),
        ];

        let detector = DuplicateDetector::with_options(DuplicateOptions {
            min_lines: 3,
            ..Default::default()
        });
        let clusters = detector.find_duplicates(&files);
        assert!(clusters.is_empty());
    }

    #[test]
    fn generates_issues_from_clusters() {
        let unit_a = make_unit("foo", "a.rs", "fn foo() {}", "hash1", 10);
        let unit_b = make_unit("bar", "b.rs", "fn bar() {}", "hash1", 10);
        let files = vec![
            make_parsed_file(vec![unit_a]),
            make_parsed_file(vec![unit_b]),
        ];

        let detector = DuplicateDetector::new();
        let issues = detector.analyze(&files);
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].category, IssueCategory::Duplicate);
    }
}
