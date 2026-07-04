use coderadar_config::EmbeddingConfig;
use coderadar_core::{
    DuplicateCluster, ExtractedUnit, Issue, IssueCategory, IssueId, Location, ParsedFile, Severity,
};
use coderadar_embedding::{EmbeddingEngine, SimilarityMatch};
use std::collections::{HashMap, HashSet};
use tracing::info;

#[cfg(feature = "semantic")]
use coderadar_embedding::{FastEmbedEngine, VectorIndex};

/// Minimum lines for semantic duplicate detection.
const MIN_SEMANTIC_LINES: u32 = 5;

/// Detects near-duplicate code using embedding similarity.
pub struct SemanticDuplicateDetector {
    min_lines: u32,
    hash_engine: EmbeddingEngine,
    #[cfg(feature = "semantic")]
    fast_engine: Option<FastEmbedEngine>,
}

impl SemanticDuplicateDetector {
    pub fn from_config(config: &EmbeddingConfig) -> Self {
        let hash_engine = EmbeddingEngine::new(
            config.model.clone(),
            config.dimensions,
            config.similarity_threshold,
        );

        #[cfg(feature = "semantic")]
        let fast_engine = if config.enabled {
            match FastEmbedEngine::try_new(&config.model, config.similarity_threshold) {
                Ok(engine) => Some(engine),
                Err(err) => {
                    tracing::warn!(
                        error = %err,
                        "FastEmbed init failed; falling back to hash embeddings"
                    );
                    None
                }
            }
        } else {
            None
        };

        Self {
            min_lines: MIN_SEMANTIC_LINES,
            hash_engine,
            #[cfg(feature = "semantic")]
            fast_engine,
        }
    }

    pub fn is_enabled(&self, config: &EmbeddingConfig) -> bool {
        config.enabled
    }

    /// Find semantic duplicate clusters, skipping units already in exact-duplicate clusters.
    pub fn find_duplicates(
        &mut self,
        files: &[ParsedFile],
        exact_duplicate_hashes: &HashSet<String>,
    ) -> Vec<DuplicateCluster> {
        let start = std::time::Instant::now();
        let units = self.collect_candidate_units(files, exact_duplicate_hashes);

        if units.len() < 2 {
            return Vec::new();
        }

        let matches = self.find_similarity_matches(&units);
        let clusters = self.matches_to_clusters(&units, &matches);

        info!(
            candidates = units.len(),
            clusters = clusters.len(),
            duration_ms = start.elapsed().as_millis(),
            "semantic duplicate detection complete"
        );

        clusters
    }

    pub fn analyze(
        &mut self,
        files: &[ParsedFile],
        exact_duplicate_hashes: &HashSet<String>,
    ) -> Vec<Issue> {
        let clusters = self.find_duplicates(files, exact_duplicate_hashes);
        self.clusters_to_issues(&clusters)
    }

    fn collect_candidate_units(
        &self,
        files: &[ParsedFile],
        exact_duplicate_hashes: &HashSet<String>,
    ) -> Vec<ExtractedUnit> {
        let mut units = Vec::new();

        for file in files {
            for unit in &file.extracted_units {
                if unit.line_count < self.min_lines {
                    continue;
                }
                if exact_duplicate_hashes.contains(&unit.structural_hash) {
                    continue;
                }
                units.push(unit.clone());
            }
        }

        units
    }

    fn find_similarity_matches(&mut self, units: &[ExtractedUnit]) -> Vec<SimilarityMatch> {
        #[cfg(feature = "semantic")]
        if self.fast_engine.is_some() {
            return Self::find_matches_fastembed(
                self.fast_engine.as_mut().unwrap(),
                &mut self.hash_engine,
                units,
            );
        }

        self.hash_engine.find_similar(units)
    }

    #[cfg(feature = "semantic")]
    fn find_matches_fastembed(
        engine: &mut FastEmbedEngine,
        hash_fallback: &mut EmbeddingEngine,
        units: &[ExtractedUnit],
    ) -> Vec<SimilarityMatch> {
        let texts: Vec<&str> = units.iter().map(|u| u.normalized_source.as_str()).collect();

        let embeddings = match engine.embed_batch(&texts) {
            Ok(vectors) => vectors,
            Err(err) => {
                tracing::warn!(error = %err, "FastEmbed batch failed; using hash fallback");
                return hash_fallback.find_similar(units);
            }
        };

        let index = VectorIndex::build_from_vectors(&embeddings, engine.similarity_threshold());
        let k = (units.len().min(32)).max(2);
        let indexed = index.find_similar_pairs(&embeddings, k);

        indexed
            .into_iter()
            .map(|m| {
                let verified =
                    VectorIndex::verify_similarity(&embeddings[m.id_a], &embeddings[m.id_b]);
                SimilarityMatch {
                    unit_a_id: units[m.id_a].id.clone(),
                    unit_b_id: units[m.id_b].id.clone(),
                    similarity: verified,
                    confidence: verified,
                    reason: "High semantic similarity via FastEmbed + HNSW index".to_string(),
                }
            })
            .filter(|m| m.similarity >= engine.similarity_threshold())
            .collect()
    }

    fn matches_to_clusters(
        &self,
        units: &[ExtractedUnit],
        matches: &[SimilarityMatch],
    ) -> Vec<DuplicateCluster> {
        let unit_map: HashMap<&str, &ExtractedUnit> =
            units.iter().map(|u| (u.id.as_str(), u)).collect();

        let mut clusters = Vec::new();
        let mut used_pairs = HashSet::new();

        for m in matches {
            let pair = if m.unit_a_id < m.unit_b_id {
                (&m.unit_a_id, &m.unit_b_id)
            } else {
                (&m.unit_b_id, &m.unit_a_id)
            };

            if !used_pairs.insert(pair) {
                continue;
            }

            let Some(unit_a) = unit_map.get(pair.0.as_str()) else {
                continue;
            };
            let Some(unit_b) = unit_map.get(pair.1.as_str()) else {
                continue;
            };

            clusters.push(DuplicateCluster {
                structural_hash: format!("semantic:{:.4}", m.similarity),
                similarity: m.similarity,
                units: vec![(*unit_a).clone(), (*unit_b).clone()],
                recommended_abstraction: Some(
                    "Extract shared logic into a common function or trait".to_string(),
                ),
            });
        }

        clusters
    }

    fn clusters_to_issues(&self, clusters: &[DuplicateCluster]) -> Vec<Issue> {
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
            let similarity_pct = (cluster.similarity * 100.0).round() as u32;

            issues.push(Issue {
                id: IssueId::new(),
                category: IssueCategory::Duplicate,
                severity: if cluster.similarity > 0.95 {
                    Severity::High
                } else if cluster.similarity > 0.88 {
                    Severity::Medium
                } else {
                    Severity::Low
                },
                title: format!("Semantic duplicate {kind_label}: {}", primary.name),
                message: format!(
                    "Found semantically similar code (~{similarity_pct}% match) between {} and {}",
                    primary.file_path, cluster.units[1].file_path
                ),
                location: primary.location.clone(),
                rule_id: format!("coderadar/semantic-duplicate/{kind_label}"),
                confidence: cluster.similarity,
                suggestion: cluster.recommended_abstraction.clone(),
                code_example: None,
                related_locations: related,
                metadata: serde_json::json!({
                    "similarity": cluster.similarity,
                    "detection": "semantic",
                    "kind": kind_label,
                }),
            });
        }

        issues
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coderadar_core::{Language, Position, Range, Span, SymbolKind};

    fn make_unit(name: &str, file: &str, source: &str, hash: &str, lines: u32) -> ExtractedUnit {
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
    fn hash_fallback_finds_identical_normalized_source() {
        let source = "fn add(a: i32, b: i32) -> i32 { a + b }";
        let unit_a = make_unit("add_a", "a.rs", source, "hash_a", 6);
        let unit_b = make_unit("add_b", "b.rs", source, "hash_b", 6);
        let files = vec![
            make_parsed_file(vec![unit_a]),
            make_parsed_file(vec![unit_b]),
        ];

        let config = EmbeddingConfig {
            enabled: true,
            model: "test".to_string(),
            dimensions: 64,
            similarity_threshold: 0.99,
        };

        let mut detector = SemanticDuplicateDetector::from_config(&config);
        let clusters = detector.find_duplicates(&files, &HashSet::new());
        assert!(!clusters.is_empty());
    }

    #[test]
    fn skips_exact_duplicate_hashes() {
        let source = "fn foo() { bar(); baz(); qux(); }";
        let unit_a = make_unit("foo", "a.rs", source, "exact_hash", 6);
        let unit_b = make_unit("bar", "b.rs", source, "exact_hash", 6);
        let files = vec![
            make_parsed_file(vec![unit_a]),
            make_parsed_file(vec![unit_b]),
        ];

        let mut exact_hashes = HashSet::new();
        exact_hashes.insert("exact_hash".to_string());

        let config = EmbeddingConfig {
            enabled: true,
            ..Default::default()
        };

        let mut detector = SemanticDuplicateDetector::from_config(&config);
        let clusters = detector.find_duplicates(&files, &exact_hashes);
        assert!(clusters.is_empty());
    }
}
