//! The rubric weights and the overall score.

use super::Step;

/// The weight of `step` in the overall score. The weights add up to 1.
pub fn weight(step: Step) -> f32 {
    match step {
        Step::Problem => 0.20,
        Step::Objectives => 0.20,
        Step::LiteratureReview => 0.10,
        Step::Methodology => 0.20,
        Step::Results => 0.15,
        Step::Conclusions => 0.10,
        Step::Consistency => 0.05,
    }
}

/// The weighted mean of the scores given, on the 0-5 scale: only the steps present count, and
/// their weights are renormalized so they add up to 1 (adr-007). A step listed twice counts
/// once, with its first score.
///
/// Returns `None` when there is nothing to average, or when a score is outside 0-5 or is not a
/// number: a number that cannot be right is never shown as a result.
pub fn overall_score(steps: &[(Step, f32)]) -> Option<f32> {
    let mut seen: Vec<Step> = Vec::new();
    let mut weighted = 0.0_f32;
    let mut total = 0.0_f32;
    for (step, score) in steps {
        if seen.contains(step) {
            continue;
        }
        if !(0.0..=5.0).contains(score) {
            return None;
        }
        seen.push(*step);
        weighted += weight(*step) * score;
        total += weight(*step);
    }
    (total > 0.0).then(|| weighted / total)
}
