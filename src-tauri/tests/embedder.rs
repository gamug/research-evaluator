//! The embedder trait and the deterministic fake used by every other test (FR-028, adr-019).

use research_evaluator_lib::embed::fake::FakeEmbedder;
use research_evaluator_lib::embed::{cosine, Embedder};

fn one(embedder: &FakeEmbedder, text: &str) -> Vec<f32> {
    embedder.embed(&[text.to_owned()]).unwrap().remove(0)
}

#[test]
fn the_same_text_gives_the_same_vector() {
    let embedder = FakeEmbedder::new(64);
    assert_eq!(
        one(&embedder, "The sample was drawn at random."),
        one(&embedder, "The sample was drawn at random.")
    );
    // Case and punctuation do not matter to the fake, as to a real sentence model.
    assert_eq!(
        one(&embedder, "The sample was drawn at random."),
        one(&embedder, "the SAMPLE was drawn, at random")
    );
    // A second instance with the same dimension agrees.
    assert_eq!(
        one(&embedder, "random sample"),
        one(&FakeEmbedder::new(64), "random sample")
    );
}

#[test]
fn vectors_are_normalized_and_have_the_stated_dimension() {
    let embedder = FakeEmbedder::new(48);
    assert_eq!(embedder.dimension(), 48);
    let texts: Vec<String> = [
        "a short text",
        "",
        "   ",
        "números y acentos: año 2026",
        "x",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    let vectors = embedder.embed(&texts).unwrap();
    assert_eq!(vectors.len(), texts.len(), "one vector per text, in order");
    for vector in &vectors {
        assert_eq!(vector.len(), 48);
        let norm: f32 = vector.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((norm - 1.0).abs() < 1e-5, "norm was {norm}");
    }
}

#[test]
fn related_texts_are_closer_than_unrelated_ones() {
    let embedder = FakeEmbedder::new(256);
    let question = one(&embedder, "How was the sample of students selected?");
    let related = one(
        &embedder,
        "The sample of students was selected by stratified random sampling.",
    );
    let unrelated = one(
        &embedder,
        "Mitochondria produce energy through respiration.",
    );
    assert!(cosine(&question, &related) > cosine(&question, &unrelated));
    assert!((cosine(&question, &question) - 1.0).abs() < 1e-5);
}

#[test]
fn an_empty_batch_gives_no_vectors_and_the_model_has_a_name() {
    let embedder = FakeEmbedder::new(16);
    assert!(embedder.embed(&[]).unwrap().is_empty());
    assert!(embedder.model_id().starts_with("fake"));
    assert_ne!(
        FakeEmbedder::new(16).model_id(),
        FakeEmbedder::new(32).model_id(),
        "a different size is a different model, so the index is rebuilt"
    );
}

#[test]
fn cosine_of_vectors_that_cannot_be_compared_is_zero() {
    assert_eq!(cosine(&[1.0, 0.0], &[1.0, 0.0, 0.0]), 0.0);
    assert_eq!(cosine(&[0.0, 0.0], &[1.0, 0.0]), 0.0);
    assert_eq!(cosine(&[], &[]), 0.0);
    assert!(
        (cosine(&[3.0, 4.0], &[3.0, 4.0]) - 1.0).abs() < 1e-6,
        "not only unit vectors"
    );
    assert!((cosine(&[1.0, 0.0], &[-1.0, 0.0]) + 1.0).abs() < 1e-6);
}

#[test]
fn a_dimension_of_zero_is_raised_to_one() {
    let embedder = FakeEmbedder::new(0);
    assert_eq!(embedder.dimension(), 1);
    assert_eq!(one(&embedder, "anything").len(), 1);
}

#[test]
fn the_embedder_can_be_shared_between_threads_as_a_trait_object() {
    let shared: std::sync::Arc<dyn Embedder> = std::sync::Arc::new(FakeEmbedder::new(32));
    let worker = std::sync::Arc::clone(&shared);
    let from_thread =
        std::thread::spawn(move || worker.embed(&["shared text".to_owned()]).unwrap())
            .join()
            .unwrap();
    assert_eq!(
        from_thread,
        shared.embed(&["shared text".to_owned()]).unwrap()
    );
}

#[test]
fn embed_query_defaults_to_embed_for_the_same_text() {
    let embedder = FakeEmbedder::new(32);
    assert_eq!(
        embedder.embed_query("what was measured?").unwrap(),
        one(&embedder, "what was measured?")
    );
}
