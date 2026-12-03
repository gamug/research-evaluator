//! The evaluation skill: the seven steps, their prompts and the result schema. The prompts live
//! in `skills/research-evaluator/` and are compiled into the application.

pub mod schema;

/// One step of the evaluation, one per rubric dimension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Step {
    Problem,
    Objectives,
    LiteratureReview,
    Methodology,
    Results,
    Conclusions,
    Consistency,
}

impl Step {
    /// The steps in the order they run.
    pub const ALL: [Step; 7] = [
        Step::Problem,
        Step::Objectives,
        Step::LiteratureReview,
        Step::Methodology,
        Step::Results,
        Step::Conclusions,
        Step::Consistency,
    ];

    /// The name the prompts and the step contract use for this step.
    pub fn key(self) -> &'static str {
        match self {
            Self::Problem => "problem",
            Self::Objectives => "objectives",
            Self::LiteratureReview => "literature",
            Self::Methodology => "methodology",
            Self::Results => "results",
            Self::Conclusions => "conclusions",
            Self::Consistency => "consistency",
        }
    }
}
