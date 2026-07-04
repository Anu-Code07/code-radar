//! Embedding engine for semantic duplicate detection.

pub mod engine;

#[cfg(feature = "semantic")]
pub mod fastembed_engine;

#[cfg(feature = "semantic")]
pub mod vector_index;

pub use engine::{EmbeddingEngine, EmbeddingResult, SimilarityMatch};

#[cfg(feature = "semantic")]
pub use fastembed_engine::{FastEmbedEngine, FastEmbedError};

#[cfg(feature = "semantic")]
pub use vector_index::{IndexedMatch, VectorIndex};
