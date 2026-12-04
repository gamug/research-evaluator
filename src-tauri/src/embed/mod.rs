//! Turning text into vectors, on this computer (FR-028, adr-019). The rest of the program sees
//! only the [`Embedder`] trait, so tests use the deterministic [`fake::FakeEmbedder`] and the
//! application uses the local ONNX model. Nothing here calls the language model.

pub mod fake;
pub mod onnx;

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

    /// The least cosine similarity at which a chunk counts as bearing on a question. Models
    /// spread their similarities differently, so the floor belongs to the model.
    fn min_similarity(&self) -> f32 {
        0.3
    }

    /// The least similarity for a chunk found only by searching the question joined with the one
    /// before it. Joining adds the earlier question's topic to the search, so a chunk of that
    /// topic scores higher for any question, related or not; this floor is above
    /// [`Embedder::min_similarity`] by that margin.
    fn min_follow_up_similarity(&self) -> f32 {
        self.min_similarity() + 0.1
    }

    /// One vector per text, in the same order. An empty batch gives an empty list.
    fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, EmbedError>;

    /// The vector of a question, to search the vectors made by [`Embedder::embed`]. Some models
    /// want a question marked differently from a passage; the default treats them alike.
    fn embed_query(&self, text: &str) -> Result<Vec<f32>, EmbedError> {
        let mut vectors = self.embed(&[text.to_owned()])?;
        vectors
            .pop()
            .ok_or_else(|| EmbedError("The embedder returned no vector.".to_owned()))
    }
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
