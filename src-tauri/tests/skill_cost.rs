//! The cost estimate grows with the text, carries a safety margin, and reports a section that
//! does not fit the model instead of cutting it.

use research_evaluator_lib::parser::model::{Document, FileKind, Section, SectionKind};
use research_evaluator_lib::skill::cost::{
    estimate_cost, estimate_cost_with_limit, CostEstimate, DEFAULT_CAP_USD,
};
use research_evaluator_lib::skill::Step;

fn doc(kinds: &[(SectionKind, usize)]) -> Document {
    let mut doc = Document::new(FileKind::Docx);
    for (kind, chars) in kinds {
        doc.sections.push(Section {
            kind: *kind,
            title: "Heading".to_owned(),
            text: "a".repeat(*chars),
        });
    }
    doc
}

#[test]
fn estimate_grows_with_section_length() {
    let short = estimate_cost(&doc(&[(SectionKind::Problem, 4_000)]));
    let long = estimate_cost(&doc(&[(SectionKind::Problem, 400_000)]));
    assert!(long.input_tokens > short.input_tokens + 90_000);
    assert!(long.usd > short.usd);
}

#[test]
fn estimate_includes_the_safety_margin() {
    // The same text with and without a margin: 400,000 characters are 100,000 tokens, so with
    // the 20 percent margin the section alone is 120,000 tokens before the prompt is added.
    let estimate = estimate_cost(&doc(&[(SectionKind::Problem, 400_000)]));
    assert!(estimate.input_tokens >= 120_000, "{estimate:?}");
    assert!(estimate.input_tokens < 130_000, "{estimate:?}");
}

#[test]
fn section_over_the_token_limit_is_reported_not_truncated() {
    let document = doc(&[
        (SectionKind::Problem, 4_000),
        (SectionKind::Results, 80_000),
    ]);
    let estimate = estimate_cost_with_limit(&document, 10_000);
    assert_eq!(estimate.over_limit, vec![Step::Results]);
    // The full text is still counted: nothing was cut to make it fit.
    assert!(estimate.input_tokens >= 24_000, "{estimate:?}");
}

#[test]
fn missing_and_empty_sections_cost_nothing() {
    let none = estimate_cost(&doc(&[]));
    assert_eq!((none.calls, none.input_tokens), (0, 0));
    assert_eq!(none.usd, 0.0);

    let empty = estimate_cost(&doc(&[(SectionKind::Problem, 0)]));
    assert_eq!(empty.calls, 0);
}

#[test]
fn the_consistency_step_is_counted_once_a_step_runs() {
    let one = estimate_cost(&doc(&[(SectionKind::Problem, 400)]));
    assert_eq!(one.calls, 2, "the problem step and the consistency step");
    let all = estimate_cost(&doc(&[
        (SectionKind::Problem, 400),
        (SectionKind::Objectives, 400),
        (SectionKind::LiteratureReview, 400),
        (SectionKind::Methodology, 400),
        (SectionKind::Results, 400),
        (SectionKind::Conclusions, 400),
    ]));
    assert_eq!(all.calls, 7);
}

#[test]
fn a_typical_paper_is_far_below_the_default_cap() {
    let paper = doc(&[
        (SectionKind::Problem, 6_000),
        (SectionKind::Objectives, 3_000),
        (SectionKind::LiteratureReview, 20_000),
        (SectionKind::Methodology, 15_000),
        (SectionKind::Results, 20_000),
        (SectionKind::Conclusions, 6_000),
    ]);
    let estimate = estimate_cost(&paper);
    assert!(!estimate.exceeds(DEFAULT_CAP_USD), "{estimate:?}");
    assert!(estimate.usd > 0.0);
}

#[test]
fn exceeding_the_cap_is_a_strict_comparison() {
    let at_cap = CostEstimate {
        input_tokens: 0,
        output_tokens: 0,
        usd: 0.5,
        calls: 0,
        over_limit: vec![],
    };
    assert!(!at_cap.exceeds(0.5));
    assert!(at_cap.exceeds(0.49));
}

#[test]
fn the_estimate_counts_every_section_of_a_kind() {
    // Two Problem sections of 200,000 characters read as one of 400,000, so the estimate is that
    // of the joined text and the cap check cannot under-report a thesis that states its problem
    // twice.
    let two = estimate_cost(&doc(&[
        (SectionKind::Problem, 200_000),
        (SectionKind::Problem, 200_000),
    ]));
    let one = estimate_cost(&doc(&[(SectionKind::Problem, 400_000)]));
    let first_only = estimate_cost(&doc(&[(SectionKind::Problem, 200_000)]));
    assert!(two.input_tokens >= one.input_tokens - 5, "{two:?} {one:?}");
    assert!(two.input_tokens > first_only.input_tokens + 40_000);
}
