//! Matching the findings of a step between two revisions, locally (FR-026). A finding is one
//! recommendation of the step's stored result.

use research_evaluator_lib::config::finding_match::match_findings;

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_finding_present_only_in_the_older_revision_is_resolved() {
    let changes = match_findings(
        &list(&[
            "Define the research questions precisely.",
            "Add a limitations paragraph.",
        ]),
        &list(&["Add a limitations paragraph."]),
    );
    assert_eq!(
        changes.resolved,
        ["Define the research questions precisely."]
    );
    assert!(changes.new.is_empty());
    assert_eq!(changes.remaining.len(), 1);
}

#[test]
fn a_finding_present_only_in_the_newer_revision_is_new() {
    let changes = match_findings(
        &list(&["Add a limitations paragraph."]),
        &list(&[
            "Add a limitations paragraph.",
            "Report the sample size and how it was chosen.",
        ]),
    );
    assert_eq!(
        changes.new,
        ["Report the sample size and how it was chosen."]
    );
    assert!(changes.resolved.is_empty());
    assert_eq!(changes.remaining.len(), 1);
}

#[test]
fn a_reworded_finding_is_matched_as_remaining() {
    let changes = match_findings(
        &list(&["Add more recent references to the literature review."]),
        &list(&["Include additional recent references in the literature review section."]),
    );
    assert!(changes.resolved.is_empty(), "{changes:?}");
    assert!(changes.new.is_empty(), "{changes:?}");
    assert_eq!(changes.remaining.len(), 1);
    // Both wordings are kept, so the view can show how the finding changed.
    assert!(changes.remaining[0].a.starts_with("Add more"));
    assert!(changes.remaining[0].b.starts_with("Include additional"));
}

#[test]
fn unrelated_findings_are_not_matched() {
    let changes = match_findings(
        &list(&["State the research objectives as measurable goals."]),
        &list(&["Describe the statistical tests used and why they fit the data."]),
    );
    assert_eq!(changes.resolved.len(), 1);
    assert_eq!(changes.new.len(), 1);
    assert!(changes.remaining.is_empty());
}

#[test]
fn swapping_the_revisions_swaps_resolved_and_new() {
    let older = list(&[
        "Define the scope.",
        "Cite primary sources for the main claims.",
    ]);
    let newer = list(&[
        "Cite primary sources for the main claims.",
        "Explain the sampling method.",
    ]);
    let forward = match_findings(&older, &newer);
    let backward = match_findings(&newer, &older);
    assert_eq!(forward.resolved, backward.new);
    assert_eq!(forward.new, backward.resolved);
    assert_eq!(forward.remaining.len(), backward.remaining.len());
    assert_eq!(forward.remaining[0].a, backward.remaining[0].b);
}

#[test]
fn a_step_without_findings_in_both_has_no_changes() {
    let changes = match_findings(&[], &[]);
    assert!(changes.resolved.is_empty() && changes.new.is_empty() && changes.remaining.is_empty());
    assert!(changes.is_empty());
}

#[test]
fn each_finding_is_matched_at_most_once() {
    // Two similar older findings and one newer: one remains, the other is resolved.
    let changes = match_findings(
        &list(&[
            "Add references to the literature review.",
            "Add references to the literature review chapter.",
        ]),
        &list(&["Add references to the literature review."]),
    );
    assert_eq!(changes.remaining.len(), 1);
    assert_eq!(changes.resolved.len(), 1);
    assert!(changes.new.is_empty());
}

#[test]
fn findings_in_spanish_are_matched_too() {
    let changes = match_findings(
        &list(&["Ampliar la revisión de la literatura con fuentes recientes."]),
        &list(&["Ampliar la revisión de literatura con más fuentes recientes."]),
    );
    assert_eq!(changes.remaining.len(), 1, "{changes:?}");
}

#[test]
fn blank_findings_are_ignored() {
    let changes = match_findings(
        &list(&["  ", "Real finding about the method."]),
        &list(&[""]),
    );
    assert_eq!(changes.resolved, ["Real finding about the method."]);
    assert!(changes.new.is_empty());
}

#[test]
fn an_inflected_short_finding_still_matches() {
    let changes = match_findings(
        &list(&["Define objectives."]),
        &list(&["Defining objective."]),
    );
    assert_eq!(changes.remaining.len(), 1, "{changes:?}");
    assert!(changes.resolved.is_empty() && changes.new.is_empty());
}

#[test]
fn short_findings_with_no_shared_stem_are_not_matched() {
    let changes = match_findings(&list(&["Revise tables."]), &list(&["Review samples."]));
    assert_eq!(changes.remaining.len(), 0, "{changes:?}");
    assert_eq!(changes.resolved.len(), 1);
    assert_eq!(changes.new.len(), 1);
}

#[test]
fn the_pairing_that_matches_the_most_findings_is_chosen() {
    // Overlaps: A1-B2 0.67 (the best pair), A1-B1 0.5, A2-B2 0.5, A2-B1 none. Taking the best pair
    // first would leave A2 and B1 unmatched; the better answer pairs A1-B1 and A2-B2.
    let older = list(&["alpha bravo delta gamma", "kappa sigma omega"]);
    let newer = list(&["alpha bravo zulu yankee", "alpha bravo delta kappa sigma"]);
    let changes = match_findings(&older, &newer);
    assert!(changes.resolved.is_empty(), "{changes:?}");
    assert!(changes.new.is_empty(), "{changes:?}");
    assert_eq!(changes.remaining.len(), 2);
    let pair = |a: &str| {
        changes
            .remaining
            .iter()
            .find(|r| r.a == a)
            .map(|r| r.b.as_str())
    };
    assert_eq!(
        pair("alpha bravo delta gamma"),
        Some("alpha bravo zulu yankee")
    );
    assert_eq!(
        pair("kappa sigma omega"),
        Some("alpha bravo delta kappa sigma")
    );
}

#[test]
fn more_findings_on_one_side_leave_the_extra_ones_unmatched() {
    let changes = match_findings(
        &list(&["one two three", "four five six", "seven eight nine"]),
        &list(&["four five six"]),
    );
    assert_eq!(changes.remaining.len(), 1);
    assert_eq!(changes.resolved.len(), 2);
    assert!(changes.new.is_empty());
}
