//! Turning text into vectors, on this computer (FR-028, adr-019). The rest of the program sees
//! only the [`Embedder`] trait, so tests use the deterministic [`fake::FakeEmbedder`] and the
//! application uses the local ONNX model. Nothing here calls the language model.

pub mod fake;

use std::fmt;

/// Why a batch of texts could not be embedded. The message never contains the texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmbedError(pub String);

impl fmt::Display for EmbedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for EmbedError {}

/// Computes one fixed-size, unit-length vector per text.
pub trait Embedder: Send + Sync {
    /// The size of every vector this embedder returns.
    fn dimension(&self) -> usize;

    /// A stable name for the model. An index made with one name is not searched with another,
    /// because their vectors are not comparable.
    fn model_id(&self) -> &str;

    /// One vector per text, in the same order. An empty batch gives an empty list.
    fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, EmbedError>;
}

/// The cosine similarity of two vectors of equal length. For unit vectors it is the dot product.
/// Vectors of different lengths, or a zero vector, give 0.
pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() {
        return 0.0;
    }
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm_a == 0.0 || norm_b == 0.0 {
        0.0
    } else {
        dot / (norm_a * norm_b)
    }
}
