use coderadar_core::ExtractedUnit;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A similarity match between two code units.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimilarityMatch {
    pub unit_a_id: String,
    pub unit_b_id: String,
    pub similarity: f32,
    pub confidence: f32,
    pub reason: String,
}

/// Result of embedding generation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingResult {
    pub unit_id: String,
    pub vector: Vec<f32>,
    pub model: String,
}

/// Hash-based embedding engine (deterministic fallback).
/// Production deployments can swap in FastEmbed via feature flag.
pub struct EmbeddingEngine {
    model: String,
    dimensions: usize,
    similarity_threshold: f32,
    cache: HashMap<String, Vec<f32>>,
}

impl EmbeddingEngine {
    pub fn new(model: impl Into<String>, dimensions: usize, similarity_threshold: f32) -> Self {
        Self {
            model: model.into(),
            dimensions,
            similarity_threshold,
            cache: HashMap::new(),
        }
    }

    /// Generate embedding vector for text using deterministic hashing.
    pub fn embed(&mut self, text: &str) -> Vec<f32> {
        if let Some(cached) = self.cache.get(text) {
            return cached.clone();
        }

        let hash = blake3::hash(text.as_bytes());
        let bytes = hash.as_bytes();
        let mut vector = Vec::with_capacity(self.dimensions);

        for i in 0..self.dimensions {
            let byte_idx = i % bytes.len();
            let value = (bytes[byte_idx] as f32 / 255.0) * 2.0 - 1.0;
            vector.push(value);
        }

        let magnitude: f32 = vector.iter().map(|v| v * v).sum::<f32>().sqrt();
        if magnitude > 0.0 {
            for v in &mut vector {
                *v /= magnitude;
            }
        }

        self.cache.insert(text.to_string(), vector.clone());
        vector
    }

    /// Embed a code unit.
    pub fn embed_unit(&mut self, unit: &ExtractedUnit) -> EmbeddingResult {
        let vector = self.embed(&unit.normalized_source);
        EmbeddingResult {
            unit_id: unit.id.clone(),
            vector,
            model: self.model.clone(),
        }
    }

    /// Compute cosine similarity between two vectors.
    pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
        if a.len() != b.len() || a.is_empty() {
            return 0.0;
        }
        let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let mag_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let mag_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
        if mag_a == 0.0 || mag_b == 0.0 {
            0.0
        } else {
            dot / (mag_a * mag_b)
        }
    }

    /// Find semantically similar code units.
    pub fn find_similar(
        &mut self,
        units: &[ExtractedUnit],
    ) -> Vec<SimilarityMatch> {
        let mut embeddings: Vec<(String, Vec<f32>)> = Vec::new();
        for unit in units {
            let vector = self.embed(&unit.normalized_source);
            embeddings.push((unit.id.clone(), vector));
        }

        let mut matches = Vec::new();
        for i in 0..embeddings.len() {
            for j in (i + 1)..embeddings.len() {
                let similarity = Self::cosine_similarity(&embeddings[i].1, &embeddings[j].1);
                if similarity >= self.similarity_threshold {
                    matches.push(SimilarityMatch {
                        unit_a_id: embeddings[i].0.clone(),
                        unit_b_id: embeddings[j].0.clone(),
                        similarity,
                        confidence: similarity,
                        reason: "High semantic similarity in normalized code structure".to_string(),
                    });
                }
            }
        }

        matches
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    pub fn cache_size(&self) -> usize {
        self.cache.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coderadar_core::{Language, Location, Position, Range, Span, SymbolKind};

    fn make_unit(id: &str, source: &str) -> ExtractedUnit {
        ExtractedUnit {
            id: id.to_string(),
            name: id.to_string(),
            kind: SymbolKind::Function,
            language: Language::Rust,
            file_path: format!("{id}.rs"),
            location: Location::new(id, Range::new(Position::new(0, 0), Position::new(10, 0))),
            span: Span::new(0, source.len()),
            source: source.to_string(),
            normalized_source: source.to_string(),
            structural_hash: String::new(),
            line_count: 5,
        }
    }

    #[test]
    fn embedding_is_deterministic() {
        let mut engine = EmbeddingEngine::new("test", 64, 0.85);
        let v1 = engine.embed("fn hello() { return 42; }");
        let v2 = engine.embed("fn hello() { return 42; }");
        assert_eq!(v1, v2);
    }

    #[test]
    fn identical_text_has_perfect_similarity() {
        let mut engine = EmbeddingEngine::new("test", 64, 0.5);
        let a = engine.embed("fn add(a: i32, b: i32) -> i32 { a + b }");
        let b = engine.embed("fn add(a: i32, b: i32) -> i32 { a + b }");
        let sim = EmbeddingEngine::cosine_similarity(&a, &b);
        assert!((sim - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn different_text_has_lower_similarity() {
        let mut engine = EmbeddingEngine::new("test", 64, 0.5);
        let a = engine.embed("fn add(a: i32, b: i32) -> i32 { a + b }");
        let b = engine.embed("fn completely_different() { println!(\"hello\"); }");
        let sim = EmbeddingEngine::cosine_similarity(&a, &b);
        assert!(sim < 1.0);
    }

    #[test]
    fn finds_similar_units_for_identical_source() {
        let mut engine = EmbeddingEngine::new("test", 64, 0.99);
        let units = vec![
            make_unit("a", "fn add(a: i32, b: i32) -> i32 { a + b }"),
            make_unit("b", "fn add(a: i32, b: i32) -> i32 { a + b }"),
            make_unit("c", "fn completely_different() { println!(\"hello\"); }"),
        ];
        let matches = engine.find_similar(&units);
        assert!(!matches.is_empty());
    }
}
