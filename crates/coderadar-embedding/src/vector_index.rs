//! Approximate nearest-neighbor index for embedding vectors.

use crate::engine::EmbeddingEngine;
use std::collections::HashSet;

#[cfg(feature = "semantic")]
use hnsw_rs::prelude::*;

/// A pair of similar vectors with cosine similarity score.
#[derive(Debug, Clone, PartialEq)]
pub struct IndexedMatch {
    pub id_a: usize,
    pub id_b: usize,
    pub similarity: f32,
}

/// HNSW-backed vector index for fast similarity search.
#[cfg(feature = "semantic")]
pub struct VectorIndex {
    hnsw: Hnsw<'static, f32, DistCosine>,
    similarity_threshold: f32,
}

#[cfg(feature = "semantic")]
impl VectorIndex {
    pub fn new(capacity: usize, similarity_threshold: f32) -> Self {
        let capacity = capacity.max(1);
        let max_nb_connection = 16;
        let max_layer = 16.min((capacity as f32).ln().trunc() as usize).max(1);
        let ef_construction = 200;
        let hnsw = Hnsw::new(
            max_nb_connection,
            capacity,
            max_layer,
            ef_construction,
            DistCosine {},
        );

        Self {
            hnsw,
            similarity_threshold,
        }
    }

    pub fn insert(&mut self, id: usize, vector: &[f32]) {
        self.hnsw.insert((vector, id));
    }

    pub fn build_from_vectors(vectors: &[Vec<f32>], similarity_threshold: f32) -> Self {
        let mut index = Self::new(vectors.len(), similarity_threshold);
        for (id, vector) in vectors.iter().enumerate() {
            index.insert(id, vector);
        }
        index.hnsw.set_searching_mode(true);
        index
    }

    /// Find all pairs above the similarity threshold using k-NN search per vector.
    pub fn find_similar_pairs(&self, vectors: &[Vec<f32>], k: usize) -> Vec<IndexedMatch> {
        let k = k.max(2).min(vectors.len());
        if vectors.len() < 2 {
            return Vec::new();
        }

        let ef_search = 64.max(k * 2);
        let mut seen = HashSet::new();
        let mut matches = Vec::new();

        for (id, vector) in vectors.iter().enumerate() {
            let neighbours = self.hnsw.search(vector, k, ef_search);
            for neighbour in neighbours {
                if neighbour.d_id == id {
                    continue;
                }

                let pair_key = if id < neighbour.d_id {
                    (id, neighbour.d_id)
                } else {
                    (neighbour.d_id, id)
                };

                if !seen.insert(pair_key) {
                    continue;
                }

                let similarity = Self::distance_to_similarity(neighbour.distance);
                if similarity >= self.similarity_threshold {
                    matches.push(IndexedMatch {
                        id_a: pair_key.0,
                        id_b: pair_key.1,
                        similarity,
                    });
                }
            }
        }

        matches
    }

    /// Convert HNSW cosine distance to cosine similarity.
    fn distance_to_similarity(distance: f32) -> f32 {
        (1.0 - distance).clamp(0.0, 1.0)
    }

    pub fn verify_similarity(vector_a: &[f32], vector_b: &[f32]) -> f32 {
        EmbeddingEngine::cosine_similarity(vector_a, vector_b)
    }
}

#[cfg(all(test, feature = "semantic"))]
mod tests {
    use super::*;

    #[test]
    fn index_finds_identical_vectors() {
        let v1 = vec![1.0, 0.0, 0.0];
        let v2 = vec![1.0, 0.0, 0.0];
        let v3 = vec![0.0, 1.0, 0.0];
        let vectors = vec![v1, v2, v3];

        let index = VectorIndex::build_from_vectors(&vectors, 0.99);
        let matches = index.find_similar_pairs(&vectors, 2);
        assert!(!matches.is_empty());
        assert!(matches.iter().any(|m| m.id_a == 0 && m.id_b == 1));
    }

    #[test]
    fn index_ignores_dissimilar_vectors() {
        let vectors = vec![
            vec![1.0, 0.0, 0.0],
            vec![0.0, 1.0, 0.0],
            vec![0.0, 0.0, 1.0],
        ];

        let index = VectorIndex::build_from_vectors(&vectors, 0.95);
        let matches = index.find_similar_pairs(&vectors, 2);
        assert!(matches.is_empty());
    }
}
