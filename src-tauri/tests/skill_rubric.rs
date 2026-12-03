//! The overall score is the weighted sum of the step scores; a step that has no score is left
//! out and the remaining weights are renormalized (adr-007).

use research_evaluator_lib::skill::rubric::{overall_score, weight};
use research_evaluator_lib::skill::Step;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn weights_sum_to_one() {
    let total: f32 = Step::ALL.iter().map(|s| weight(*s)).sum();
    assert!(close(total, 1.0), "{total}");
}

#[test]
fn the_weights_are_the_rubric_weights() {
    let expected = [0.20, 0.20, 0.10, 0.20, 0.15, 0.10, 0.05];
    for (step, expected) in Step::ALL.iter().zip(expected) {
        assert!(close(weight(*step), expected), "{step:?}");
    }
}

#[test]
fn all_fives_give_five() {
    let steps: Vec<(Step, f32)> = Step::ALL.iter().map(|s| (*s, 5.0)).collect();
    assert!(close(overall_score(&steps).unwrap(), 5.0));
}

#[test]
fn prd_example_scores_match_the_weighted_sum() {
    // 0.20*4 + 0.20*3 + 0.10*5 + 0.20*2 + 0.15*4 + 0.10*3 + 0.05*5 = 3.45
    let scores = [4.0, 3.0, 5.0, 2.0, 4.0, 3.0, 5.0];
    let steps: Vec<(Step, f32)> = Step::ALL.iter().copied().zip(scores).collect();
    assert!(close(overall_score(&steps).unwrap(), 3.45));
}

#[test]
fn not_found_sections_are_excluded_and_weights_renormalized() {
    // Methodology missing: the other six weights are divided by 0.80.
    let steps = [
        (Step::Problem, 4.0),
        (Step::Objectives, 4.0),
        (Step::LiteratureReview, 4.0),
        (Step::Results, 4.0),
        (Step::Conclusions, 4.0),
        (Step::Consistency, 4.0),
    ];
    assert!(close(overall_score(&steps).unwrap(), 4.0));
    let steps = [
        (Step::Problem, 5.0),
        (Step::Objectives, 3.0),
        (Step::LiteratureReview, 4.0),
        (Step::Results, 2.0),
        (Step::Conclusions, 3.0),
        (Step::Consistency, 5.0),
    ];
    // (0.20*5 + 0.20*3 + 0.10*4 + 0.15*2 + 0.10*3 + 0.05*5) / 0.80 = 2.85 / 0.80
    assert!(close(overall_score(&steps).unwrap(), 2.85 / 0.80));
}

#[test]
fn all_sections_missing_gives_no_overall_score() {
    assert_eq!(overall_score(&[]), None);
}

#[test]
fn the_order_of_the_steps_does_not_matter() {
    let forward = [(Step::Problem, 5.0), (Step::Results, 1.0)];
    let backward = [(Step::Results, 1.0), (Step::Problem, 5.0)];
    assert_eq!(overall_score(&forward), overall_score(&backward));
}

#[test]
fn a_repeated_step_is_counted_once() {
    // The first score of a step wins, so the weights never add up to more than one.
    let steps = [(Step::Problem, 5.0), (Step::Problem, 1.0)];
    assert!(close(overall_score(&steps).unwrap(), 5.0));
}

#[test]
fn an_out_of_range_or_invalid_score_gives_no_overall_score() {
    assert_eq!(overall_score(&[(Step::Problem, 5.5)]), None);
    assert_eq!(overall_score(&[(Step::Problem, -1.0)]), None);
    assert_eq!(overall_score(&[(Step::Problem, f32::NAN)]), None);
}
