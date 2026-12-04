//! A deterministic embedder for tests: each word is hashed into one of `dimension` slots, so
//! texts that share words have close vectors. It needs no model file and no network.

use super::{EmbedError, Embedder};

/// Hashes words into a normalized bag-of-words vector.
#[derive(Debug, Clone)]
pub struct FakeEmbedder {
    dimension: usize,
    name: String,
}

impl FakeEmbedder {
    /// A fake that returns vectors of `dimension` numbers (at least 1).
    pub fn new(dimension: usize) -> Self {
        let dimension = dimension.max(1);
        Self {
            dimension,
            name: format!("fake-{dimension}"),
        }
    }

    fn vector(&self, text: &str) -> Vec<f32> {
        let mut vector = vec![0.0_f32; self.dimension];
        for word in text
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
        {
            let hash = fnv1a(&word.to_lowercase());
            let slot = (hash % self.dimension as u64) as usize;
            let sign = if hash >> 40 & 1 == 0 { 1.0 } else { -1.0 };
            vector[slot] += sign;
        }
        let norm = vector.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm == 0.0 {
            // Text with no words still has to give a unit vector.
            vector[0] = 1.0;
        } else {
            for value in &mut vector {
                *value /= norm;
            }
        }
        vector
    }
}

/// FNV-1a, 64 bits: small, stable across runs and platforms (unlike `DefaultHasher`).
fn fnv1a(text: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

impl Embedder for FakeEmbedder {
    fn dimension(&self) -> usize {
        self.dimension
    }

    fn model_id(&self) -> &str {
        &self.name
    }

    fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, EmbedError> {
        Ok(texts.iter().map(|text| self.vector(text)).collect())
    }
}
