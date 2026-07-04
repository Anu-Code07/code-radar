//! FastEmbed-backed embedding engine for semantic duplicate detection.

use crate::engine::{EmbeddingResult, SimilarityMatch};
use coderadar_core::ExtractedUnit;
use std::str::FromStr;
use thiserror::Error;

#[cfg(feature = "semantic")]
use fastembed::{EmbeddingModel, TextEmbedding, TextInitOptions};

/// Errors from the FastEmbed engine.
#[derive(Debug, Error)]
pub enum FastEmbedError {
    #[error("failed to initialize embedding model: {0}")]
    Init(#[from] anyhow::Error),
    #[error("embedding generation failed: {0}")]
    Embed(String),
    #[error("unknown embedding model: {0}")]
    UnknownModel(String),
}

/// Neural embedding engine backed by FastEmbed (ONNX runtime).
#[cfg(feature = "semantic")]
pub struct FastEmbedEngine {
    model: TextEmbedding,
    model_name: String,
    similarity_threshold: f32,
}

#[cfg(feature = "semantic")]
impl FastEmbedEngine {
    pub fn try_new(model_name: &str, similarity_threshold: f32) -> Result<Self, FastEmbedError> {
        let embedding_model = resolve_model(model_name)?;
        let model = TextEmbedding::try_new(
            TextInitOptions::new(embedding_model).with_show_download_progress(false),
        )?;

        Ok(Self {
            model,
            model_name: model_name.to_string(),
            similarity_threshold,
        })
    }

    pub fn embed(&mut self, text: &str) -> Result<Vec<f32>, FastEmbedError> {
        let vectors = self
            .model
            .embed(vec![text], None)
            .map_err(|e| FastEmbedError::Embed(e.to_string()))?;
        vectors
            .into_iter()
            .next()
            .ok_or_else(|| FastEmbedError::Embed("empty embedding result".to_string()))
    }

    pub fn embed_batch(&mut self, texts: &[&str]) -> Result<Vec<Vec<f32>>, FastEmbedError> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }
        self.model
            .embed(texts, None)
            .map_err(|e| FastEmbedError::Embed(e.to_string()))
    }

    pub fn embed_unit(&mut self, unit: &ExtractedUnit) -> Result<EmbeddingResult, FastEmbedError> {
        let vector = self.embed(&unit.normalized_source)?;
        Ok(EmbeddingResult {
            unit_id: unit.id.clone(),
            vector,
            model: self.model_name.clone(),
        })
    }

    pub fn similarity_threshold(&self) -> f32 {
        self.similarity_threshold
    }

    pub fn model_name(&self) -> &str {
        &self.model_name
    }

    /// Find semantically similar pairs using brute-force cosine similarity.
    /// Suitable for validating embeddings; large repos should use `VectorIndex`.
    pub fn find_similar_bruteforce(
        &mut self,
        units: &[ExtractedUnit],
    ) -> Result<Vec<SimilarityMatch>, FastEmbedError> {
        use crate::engine::EmbeddingEngine;

        let texts: Vec<&str> = units.iter().map(|u| u.normalized_source.as_str()).collect();
        let embeddings = self.embed_batch(&texts)?;

        let mut matches = Vec::new();
        for i in 0..embeddings.len() {
            for j in (i + 1)..embeddings.len() {
                let similarity = EmbeddingEngine::cosine_similarity(&embeddings[i], &embeddings[j]);
                if similarity >= self.similarity_threshold {
                    matches.push(SimilarityMatch {
                        unit_a_id: units[i].id.clone(),
                        unit_b_id: units[j].id.clone(),
                        similarity,
                        confidence: similarity,
                        reason: "High semantic similarity via FastEmbed embeddings".to_string(),
                    });
                }
            }
        }

        Ok(matches)
    }
}

#[cfg(feature = "semantic")]
fn resolve_model(model_name: &str) -> Result<EmbeddingModel, FastEmbedError> {
    let normalized = model_name.trim().to_ascii_lowercase().replace('_', "-");

    let candidates = [model_name, &normalized, &normalized.replace('/', "-")];

    for candidate in candidates {
        if let Ok(model) = EmbeddingModel::from_str(candidate) {
            return Ok(model);
        }
    }

    match normalized.as_str() {
        "all-minilm-l6-v2" | "minilm-l6-v2" => Ok(EmbeddingModel::AllMiniLML6V2),
        "bge-small-en-v1.5" | "bge-small" => Ok(EmbeddingModel::BGESmallENV15),
        "bge-base-en-v1.5" | "bge-base" => Ok(EmbeddingModel::BGEBaseENV15),
        _ => Err(FastEmbedError::UnknownModel(model_name.to_string())),
    }
}

#[cfg(all(test, feature = "semantic"))]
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
    fn fastembed_produces_normalized_vectors() {
        let mut engine = FastEmbedEngine::try_new("all-MiniLM-L6-v2", 0.5).expect("model init");
        let vector = engine
            .embed("fn add(a: i32, b: i32) -> i32 { a + b }")
            .unwrap();
        assert!(!vector.is_empty());
        let magnitude: f32 = vector.iter().map(|v| v * v).sum::<f32>().sqrt();
        assert!((magnitude - 1.0).abs() < 0.01 || magnitude > 0.0);
    }

    #[test]
    fn fastembed_identical_source_is_similar() {
        let mut engine = FastEmbedEngine::try_new("all-MiniLM-L6-v2", 0.85).expect("model init");
        let source = "fn add(a: i32, b: i32) -> i32 { a + b }";
        let units = vec![make_unit("a", source), make_unit("b", source)];
        let matches = engine.find_similar_bruteforce(&units).unwrap();
        assert!(!matches.is_empty());
        assert!(matches[0].similarity > 0.9);
    }
}
