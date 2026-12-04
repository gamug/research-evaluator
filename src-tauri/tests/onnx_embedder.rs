//! The ONNX embedder (FR-028, adr-019). The tests that need the real model are `#[ignore]` and run
//! only where `scripts/fetch-model.mjs` has put the model in `src-tauri/resources/models/`.

use std::path::{Path, PathBuf};
use std::time::Instant;

use research_evaluator_lib::embed::onnx::{
    OnnxEmbedder, MODEL_DIMENSION, MODEL_FILE, TOKENIZER_FILE,
};
use research_evaluator_lib::embed::{cosine, Embedder};

fn real_model_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("resources")
        .join("models")
        .join("multilingual-e5-small")
}

#[test]
fn a_missing_model_file_gives_a_clear_error() {
    let dir = tempfile::tempdir().unwrap();
    let error = OnnxEmbedder::load(dir.path())
        .err()
        .expect("no model, no embedder");
    assert!(error.0.contains("missing"), "{error}");
    assert!(error.0.contains(MODEL_FILE), "names the file: {error}");
    // The message says what to do and does not leak the folder of the user's documents.
    assert!(error.0.contains("Reinstall"), "{error}");

    // The model is there but the tokenizer is not.
    std::fs::write(dir.path().join(MODEL_FILE), b"x").unwrap();
    let error = OnnxEmbedder::load(dir.path()).err().unwrap();
    assert!(error.0.contains(TOKENIZER_FILE), "{error}");
}

#[test]
fn a_model_with_a_wrong_checksum_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(MODEL_FILE), b"not the model").unwrap();
    std::fs::write(dir.path().join(TOKENIZER_FILE), b"{}").unwrap();
    let error = OnnxEmbedder::load(dir.path())
        .err()
        .expect("altered files are refused");
    assert!(error.0.contains("checksum"), "{error}");
    assert!(error.0.contains(MODEL_FILE), "{error}");
}

#[test]
#[ignore = "needs the model files from scripts/fetch-model.mjs"]
fn embeds_a_sentence_to_the_model_dimension() {
    let started = Instant::now();
    let embedder = OnnxEmbedder::load(&real_model_folder()).unwrap();
    println!("load (with checksums): {:?}", started.elapsed());
    assert_eq!(embedder.dimension(), MODEL_DIMENSION);
    assert_eq!(embedder.model_id(), "multilingual-e5-small-int8");

    let passages = vec![
        "The sample was selected by stratified random sampling of 400 students.".to_owned(),
        "La muestra se seleccionó mediante muestreo aleatorio estratificado de 400 estudiantes."
            .to_owned(),
        "Mitochondria produce most of the energy of the cell.".to_owned(),
    ];
    let vectors = embedder.embed(&passages).unwrap();
    assert_eq!(vectors.len(), 3);
    for vector in &vectors {
        assert_eq!(vector.len(), MODEL_DIMENSION);
        let norm: f32 = vector.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((norm - 1.0).abs() < 1e-3, "norm {norm}");
    }
    // The same idea in two languages is closer than an unrelated sentence.
    assert!(cosine(&vectors[0], &vectors[1]) > cosine(&vectors[0], &vectors[2]));
    // A question finds its passage, in either language.
    let query = embedder
        .embed_query("How were the students chosen?")
        .unwrap();
    assert!(cosine(&query, &vectors[0]) > cosine(&query, &vectors[2]));
    let consulta = embedder
        .embed_query("¿Cómo se eligió a los estudiantes?")
        .unwrap();
    assert!(cosine(&consulta, &vectors[1]) > cosine(&consulta, &vectors[2]));
}

#[test]
#[ignore = "spike: needs the model files; prints the time to embed a long document"]
fn spike_time_to_embed_a_thirty_page_document() {
    let embedder = OnnxEmbedder::load(&real_model_folder()).unwrap();
    // About 30 pages: 500 words a page is roughly 3,000 characters, so about 100 chunks of 900.
    let sentence = "The results show a significant improvement in reading comprehension after the intervention. ";
    let chunk = sentence.repeat(10);
    let chunks: Vec<String> = (0..100).map(|n| format!("{n}: {chunk}")).collect();
    let started = Instant::now();
    let vectors = embedder.embed(&chunks).unwrap();
    let elapsed = started.elapsed();
    println!(
        "embedded {} chunks of {} characters in {:?}",
        vectors.len(),
        chunk.len(),
        elapsed
    );
    assert_eq!(vectors.len(), 100);
}

#[test]
#[ignore = "needs the model files from scripts/fetch-model.mjs"]
fn a_text_longer_than_the_model_input_is_cut_not_refused() {
    let embedder = OnnxEmbedder::load(&real_model_folder()).unwrap();
    // About 3,000 tokens, far over the 512 the model reads.
    let long = "the intervention improved reading comprehension. ".repeat(400);
    let vector = embedder.embed(&[long, "short".to_owned()]).unwrap();
    assert_eq!(vector.len(), 2);
    for v in &vector {
        let norm: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((norm - 1.0).abs() < 1e-3, "norm {norm}");
    }
}

#[test]
#[ignore = "needs the model files from scripts/fetch-model.mjs"]
fn two_embedders_can_live_in_one_process() {
    // The indexing worker and the question embedder each load their own copy (`lib.rs`), and the
    // runtime allows one environment per process: the second load used to fail with "only one
    // environment is allowed per process", so chatting about a revision showed that error.
    let folder = real_model_folder();
    let first = OnnxEmbedder::load(&folder).expect("the first load works");
    let second = OnnxEmbedder::load(&folder).unwrap_or_else(|error| {
        panic!("the second load must work too: {error}");
    });
    let text = vec!["a random sample".to_owned()];
    assert_eq!(
        first.embed(&text).unwrap()[0].len(),
        second.embed(&text).unwrap()[0].len()
    );
}
