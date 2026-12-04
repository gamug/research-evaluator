//! The local embedding model (FR-028, adr-019): multilingual-e5-small, int8, run on the CPU with
//! ONNX Runtime. The files are shipped with the installer and checked against a SHA-256 when they
//! are loaded, so a damaged or swapped file is refused. Nothing is downloaded at run time and the
//! text never leaves the computer.

use std::fs::File;
use std::io;
use std::path::Path;
use std::sync::Mutex;

use ort::environment::Environment;
use ort::session::Session;
use ort::value::Tensor;
use sha2::{Digest, Sha256};
use tokenizers::Tokenizer;

use super::{EmbedError, Embedder};

/// The name of the model, stored with every index so a different model forces a re-index.
pub const MODEL_ID: &str = "multilingual-e5-small-int8";
/// The size of the vectors the model returns.
pub const MODEL_DIMENSION: usize = 384;
/// The model file inside the model folder.
pub const MODEL_FILE: &str = "model_quantized.onnx";
/// The tokenizer file inside the model folder.
pub const TOKENIZER_FILE: &str = "tokenizer.json";
/// SHA-256 of `model_quantized.onnx` (118,308,185 bytes) from `Xenova/multilingual-e5-small`.
pub const MODEL_SHA256: &str = "f80102d3f2a1229f387d3c81909990d8945513e347b0eab049f7de3c6f98c193";
/// SHA-256 of `tokenizer.json` from the same repository.
pub const TOKENIZER_SHA256: &str =
    "0b44a9d7b51c3c62626640cda0e2c2f70fdacdc25bbbd68038369d14ebdf4c39";

/// The longest input in tokens, counting the two special ones. Longer text is cut at the end.
const MAX_TOKENS: usize = 512;
/// Texts embedded in one model run, to keep memory bounded.
const BATCH: usize = 16;
/// Threads for the model. Two keeps the interface responsive while indexing in the background.
const THREADS: usize = 2;

/// The e5 models want a marker before the text: `passage: ` for what is stored and `query: ` for
/// the question.
const PASSAGE_PREFIX: &str = "passage: ";
const QUERY_PREFIX: &str = "query: ";

/// The one ONNX Runtime environment of the process, created by the first load and shared by every
/// embedder after it. The runtime refuses a second environment ("only one environment is allowed
/// per process"), and the indexing worker and the question embedder each load a model of their own
/// so that asking never waits behind an index being built: they share the environment and keep one
/// session each.
fn shared_environment() -> Result<Environment, EmbedError> {
    static ENVIRONMENT: Mutex<Option<Environment>> = Mutex::new(None);
    let mut slot = ENVIRONMENT.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(environment) = slot.as_ref() {
        return Ok(environment.clone());
    }
    let environment = ort::init()
        .with_name("research-evaluator")
        .with_telemetry(false)
        .build()
        .map_err(failed)?;
    *slot = Some(environment.clone());
    Ok(environment)
}

/// The embedding model loaded in memory.
pub struct OnnxEmbedder {
    session: Mutex<Session>,
    tokenizer: Tokenizer,
    /// Whether the model declares a `token_type_ids` input (this one does not, but others do).
    wants_token_types: bool,
    pad_id: i64,
}

impl OnnxEmbedder {
    /// Loads the model and the tokenizer from `folder` after checking both files against their
    /// SHA-256. The errors are sentences for the user and name only the file, not its folder.
    pub fn load(folder: &Path) -> Result<Self, EmbedError> {
        let model = folder.join(MODEL_FILE);
        let tokenizer_file = folder.join(TOKENIZER_FILE);
        for (path, name) in [(&model, MODEL_FILE), (&tokenizer_file, TOKENIZER_FILE)] {
            if !path.is_file() {
                return Err(EmbedError(format!(
                    "The embedding model file {name} is missing. Reinstall the application."
                )));
            }
        }
        verify(&model, MODEL_FILE, MODEL_SHA256)?;
        verify(&tokenizer_file, TOKENIZER_FILE, TOKENIZER_SHA256)?;

        let tokenizer = Tokenizer::from_file(&tokenizer_file).map_err(|_| {
            EmbedError(format!(
                "The embedding model file {TOKENIZER_FILE} could not be read. Reinstall the application."
            ))
        })?;
        let pad_id = tokenizer.token_to_id("<pad>").map_or(1, i64::from);

        let environment = shared_environment()?;
        let session = Session::builder(&environment)
            .map_err(failed)?
            .with_intra_threads(THREADS)
            .map_err(failed)?
            .commit_from_file(&model)
            .map_err(failed)?;
        let wants_token_types = session
            .inputs()
            .iter()
            .any(|input| input.name() == "token_type_ids");
        Ok(Self {
            session: Mutex::new(session),
            tokenizer,
            wants_token_types,
            pad_id,
        })
    }

    /// Embeds `texts` after putting `prefix` in front of each.
    fn run(&self, prefix: &str, texts: &[String]) -> Result<Vec<Vec<f32>>, EmbedError> {
        let mut vectors = Vec::with_capacity(texts.len());
        for batch in texts.chunks(BATCH) {
            vectors.extend(self.run_batch(prefix, batch)?);
        }
        Ok(vectors)
    }

    fn run_batch(&self, prefix: &str, texts: &[String]) -> Result<Vec<Vec<f32>>, EmbedError> {
        let mut rows: Vec<Vec<i64>> = Vec::with_capacity(texts.len());
        for text in texts {
            let encoding = self
                .tokenizer
                .encode(format!("{prefix}{text}"), true)
                .map_err(|_| EmbedError("The text could not be tokenized.".to_owned()))?;
            let mut ids: Vec<i64> = encoding.get_ids().iter().map(|id| i64::from(*id)).collect();
            if ids.len() > MAX_TOKENS {
                // Keep the closing special token at the end.
                let last = ids[ids.len() - 1];
                ids.truncate(MAX_TOKENS - 1);
                ids.push(last);
            }
            rows.push(ids);
        }
        let width = rows.iter().map(Vec::len).max().unwrap_or(0);
        if width == 0 {
            return Ok(vec![]);
        }
        let batch = rows.len();
        let mut ids = Vec::with_capacity(batch * width);
        let mut mask = Vec::with_capacity(batch * width);
        for row in &rows {
            ids.extend(row.iter().copied());
            ids.extend(std::iter::repeat_n(self.pad_id, width - row.len()));
            mask.extend(std::iter::repeat_n(1_i64, row.len()));
            mask.extend(std::iter::repeat_n(0_i64, width - row.len()));
        }

        let mut session = self
            .session
            .lock()
            .map_err(|_| EmbedError("The embedding model is not available.".to_owned()))?;
        let ids_tensor = Tensor::from_array((vec![batch, width], ids)).map_err(failed)?;
        let mask_tensor = Tensor::from_array((vec![batch, width], mask.clone())).map_err(failed)?;
        let outputs = if self.wants_token_types {
            let types = Tensor::from_array((vec![batch, width], vec![0_i64; batch * width]))
                .map_err(failed)?;
            session
                .run(ort::inputs![
                    "input_ids" => ids_tensor,
                    "attention_mask" => mask_tensor,
                    "token_type_ids" => types
                ])
                .map_err(failed)?
        } else {
            session
                .run(ort::inputs!["input_ids" => ids_tensor, "attention_mask" => mask_tensor])
                .map_err(failed)?
        };
        let (shape, hidden) = outputs[0].try_extract_tensor::<f32>().map_err(failed)?;
        if shape.len() != 3 || shape[2] as usize != MODEL_DIMENSION || shape[1] as usize != width {
            return Err(EmbedError(
                "The embedding model returned an unexpected shape.".to_owned(),
            ));
        }
        Ok(mean_pool(hidden, &mask, batch, width))
    }
}

/// Averages the token vectors of each text over the tokens that are not padding, then scales the
/// result to length 1. `hidden` is `[batch, width, MODEL_DIMENSION]` and `mask` is `[batch, width]`.
fn mean_pool(hidden: &[f32], mask: &[i64], batch: usize, width: usize) -> Vec<Vec<f32>> {
    (0..batch)
        .map(|row| {
            let mut sum = vec![0.0_f32; MODEL_DIMENSION];
            let mut count = 0.0_f32;
            for token in 0..width {
                if mask[row * width + token] == 0 {
                    continue;
                }
                count += 1.0;
                let start = (row * width + token) * MODEL_DIMENSION;
                for (slot, value) in sum.iter_mut().zip(&hidden[start..start + MODEL_DIMENSION]) {
                    *slot += value;
                }
            }
            let norm = sum.iter().map(|x| x * x).sum::<f32>().sqrt();
            if count > 0.0 && norm > 0.0 {
                for slot in &mut sum {
                    *slot /= norm;
                }
            }
            sum
        })
        .collect()
}

/// Checks the SHA-256 of a model file. The error names the file, never the folder.
fn verify(path: &Path, name: &str, expected: &str) -> Result<(), EmbedError> {
    let damaged = || {
        EmbedError(format!(
            "The embedding model file {name} could not be read. Reinstall the application."
        ))
    };
    let mut file = File::open(path).map_err(|_| damaged())?;
    let mut hasher = Sha256::new();
    io::copy(&mut file, &mut hasher).map_err(|_| damaged())?;
    let actual: String = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if actual == expected {
        Ok(())
    } else {
        Err(EmbedError(format!(
            "The embedding model file {name} failed its checksum, so it is damaged or was changed. Reinstall the application."
        )))
    }
}

/// A model failure as a sentence. The runtime's message describes the model run, not the text.
fn failed(error: impl std::fmt::Display) -> EmbedError {
    EmbedError(format!("The embedding model failed: {error}"))
}

impl Embedder for OnnxEmbedder {
    fn dimension(&self) -> usize {
        MODEL_DIMENSION
    }

    fn model_id(&self) -> &str {
        MODEL_ID
    }

    /// The e5 models give every pair of texts a high similarity. Measured with this model on
    /// short passages and questions in English and Spanish: a question about a passage scored
    /// 0.81 to 0.88 with it, unrelated questions 0.65 to 0.74 with every passage. 0.78 keeps the
    /// first and drops the second; see `a_question_the_document_does_not_touch_finds_nothing`.
    fn min_similarity(&self) -> f32 {
        0.78
    }

    /// Measured the same way, for a question joined with the one before it: follow-ups scored
    /// 0.83 to 0.88 with the chunk the earlier question was about, unrelated questions 0.80 at
    /// most. See `a_follow_up_finds_what_the_previous_question_was_about`.
    fn min_follow_up_similarity(&self) -> f32 {
        0.82
    }

    fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, EmbedError> {
        self.run(PASSAGE_PREFIX, texts)
    }

    fn embed_query(&self, text: &str) -> Result<Vec<f32>, EmbedError> {
        let mut vectors = self.run(QUERY_PREFIX, &[text.to_owned()])?;
        vectors
            .pop()
            .ok_or_else(|| EmbedError("The embedding model returned no vector.".to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padding_does_not_count_in_the_mean() {
        // Two texts, three positions. The second text has one real token and two padding
        // positions that hold a large value, which must be ignored.
        let mut hidden = vec![0.0_f32; 2 * 3 * MODEL_DIMENSION];
        let set = |hidden: &mut Vec<f32>, row: usize, token: usize, first: f32, second: f32| {
            let start = (row * 3 + token) * MODEL_DIMENSION;
            hidden[start] = first;
            hidden[start + 1] = second;
        };
        set(&mut hidden, 0, 0, 3.0, 0.0);
        set(&mut hidden, 0, 1, 1.0, 0.0);
        set(&mut hidden, 0, 2, 2.0, 0.0);
        set(&mut hidden, 1, 0, 0.0, 5.0);
        set(&mut hidden, 1, 1, 900.0, 900.0);
        set(&mut hidden, 1, 2, 900.0, 900.0);
        let mask = [1, 1, 1, 1, 0, 0];
        let pooled = mean_pool(&hidden, &mask, 2, 3);
        // Row 0 averages to (2, 0) and row 1 to (0, 5); both are scaled to length 1.
        assert!((pooled[0][0] - 1.0).abs() < 1e-6 && pooled[0][1].abs() < 1e-6);
        assert!(pooled[1][0].abs() < 1e-6 && (pooled[1][1] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_text_with_no_real_token_stays_a_zero_vector_not_nan() {
        let hidden = vec![1.0_f32; MODEL_DIMENSION * 2];
        let pooled = mean_pool(&hidden, &[0, 0], 1, 2);
        assert!(pooled[0].iter().all(|x| *x == 0.0));
    }
}
