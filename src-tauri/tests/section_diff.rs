//! The paragraph-level diff of one section between two revisions (FR-026).

use std::time::{Duration, Instant};

use research_evaluator_lib::config::section_diff::{diff_text, MAX_PARAGRAPHS_SHOWN};

fn text(paragraphs: &[&str]) -> String {
    paragraphs.join("\n\n")
}

#[test]
fn an_added_paragraph_is_reported_as_added() {
    let diff = diff_text(
        &text(&["First idea.", "Second idea."]),
        &text(&["First idea.", "A new point.", "Second idea."]),
    );
    assert_eq!(diff.added, ["A new point."]);
    assert!(diff.removed.is_empty());
    assert_eq!(diff.paragraphs_added, 1);
    assert_eq!(diff.paragraphs_removed, 0);
    assert_eq!(diff.paragraphs_kept, 2);
}

#[test]
fn a_removed_paragraph_is_reported_as_removed() {
    let diff = diff_text(
        &text(&["First idea.", "Dropped point.", "Second idea."]),
        &text(&["First idea.", "Second idea."]),
    );
    assert_eq!(diff.removed, ["Dropped point."]);
    assert!(diff.added.is_empty());
    assert_eq!(diff.paragraphs_kept, 2);
}

#[test]
fn an_edited_paragraph_is_one_removed_and_one_added() {
    let diff = diff_text(
        &text(&["Same.", "The sample was 40 people."]),
        &text(&["Same.", "The sample was 120 people."]),
    );
    assert_eq!(diff.removed, ["The sample was 40 people."]);
    assert_eq!(diff.added, ["The sample was 120 people."]);
    assert_eq!(diff.paragraphs_kept, 1);
}

#[test]
fn an_unchanged_section_has_no_diff() {
    // Layout and case do not count as a change, as in the stored section hashes.
    let diff = diff_text(
        &text(&["Same words here.", "More  words."]),
        &text(&["same words   here.", "More words."]),
    );
    assert_eq!(diff.paragraphs_added, 0);
    assert_eq!(diff.paragraphs_removed, 0);
    assert_eq!(diff.paragraphs_kept, 2);
    assert!(diff.is_unchanged());
}

#[test]
fn word_counts_are_per_revision_and_the_delta_is_b_minus_a() {
    let diff = diff_text("one two three", "one two three four five");
    assert_eq!(diff.words_a, 3);
    assert_eq!(diff.words_b, 5);
    assert_eq!(diff.words_delta, 2);
    let shrunk = diff_text("one two three four", "one");
    assert_eq!(shrunk.words_delta, -3);
}

#[test]
fn moving_a_paragraph_is_not_a_change_of_its_words() {
    // The longest common subsequence keeps the order that agrees; the moved one shows as
    // removed and added, but nothing else does.
    let diff = diff_text(&text(&["A.", "B.", "C."]), &text(&["B.", "C.", "A."]));
    assert_eq!(diff.paragraphs_kept, 2);
    assert_eq!(diff.paragraphs_added, 1);
    assert_eq!(diff.paragraphs_removed, 1);
}

#[test]
fn a_new_section_is_all_added_and_a_dropped_one_is_all_removed() {
    let added = diff_text("", &text(&["One.", "Two."]));
    assert_eq!(added.paragraphs_added, 2);
    assert_eq!(added.paragraphs_kept, 0);
    assert_eq!(added.words_a, 0);
    let removed = diff_text(&text(&["One.", "Two."]), "");
    assert_eq!(removed.paragraphs_removed, 2);
}

#[test]
fn the_paragraphs_shown_are_bounded_but_the_counts_are_not() {
    let many: Vec<String> = (0..MAX_PARAGRAPHS_SHOWN + 30)
        .map(|i| format!("New paragraph number {i}."))
        .collect();
    let refs: Vec<&str> = many.iter().map(String::as_str).collect();
    let diff = diff_text("", &text(&refs));
    assert_eq!(diff.added.len(), MAX_PARAGRAPHS_SHOWN);
    assert_eq!(diff.paragraphs_added, MAX_PARAGRAPHS_SHOWN + 30);
    // The first ones are kept, in order.
    assert_eq!(diff.added[0], "New paragraph number 0.");
}

#[test]
fn repeated_paragraphs_are_matched_one_to_one() {
    let diff = diff_text(
        &text(&["Again.", "Again."]),
        &text(&["Again.", "Again.", "Again."]),
    );
    assert_eq!(diff.paragraphs_kept, 2);
    assert_eq!(diff.paragraphs_added, 1);
}

#[test]
fn a_very_long_section_is_diffed_within_a_time_bound() {
    // 30,000 paragraphs each side, almost none in common: a full table would be 900 million cells.
    let a: Vec<String> = (0..30_000)
        .map(|i| format!("Old paragraph {i} text."))
        .collect();
    let b: Vec<String> = (0..30_000)
        .map(|i| format!("New paragraph {i} text."))
        .collect();
    let a = a.join("\n\n");
    let b = b.join("\n\n");
    let started = Instant::now();
    let diff = diff_text(&a, &b);
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "took {:?}",
        started.elapsed()
    );
    assert_eq!(diff.paragraphs_added, 30_000);
    assert_eq!(diff.paragraphs_removed, 30_000);
    // Too long for the exact table, and it says so.
    assert!(diff.approximate);
}

#[test]
fn a_long_section_with_a_few_edits_is_still_exact() {
    let a: Vec<String> = (0..20_000).map(|i| format!("Paragraph {i}.")).collect();
    let mut b = a.clone();
    b[10_000] = "An edited paragraph.".to_owned();
    b.insert(5, "An inserted paragraph.".to_owned());
    let diff = diff_text(&a.join("\n\n"), &b.join("\n\n"));
    assert_eq!(diff.paragraphs_kept, 19_999);
    assert_eq!(diff.paragraphs_added, 2);
    assert_eq!(diff.paragraphs_removed, 1);
}
