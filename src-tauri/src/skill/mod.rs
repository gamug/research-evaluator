//! The evaluation skill: the seven steps, their prompts and the result schema. The prompts live
//! in `skills/research-evaluator/` and are compiled into the application.

pub mod cost;
pub mod outline;
pub mod progress;
pub mod retry;
pub mod rubric;
pub mod run;
pub mod schema;

use serde::{Deserialize, Serialize};

use crate::parser::model::SectionKind;

/// One step of the evaluation, one per rubric dimension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Step {
    Problem,
    Objectives,
    #[serde(rename = "literature")]
    LiteratureReview,
    Methodology,
    Results,
    Conclusions,
    Consistency,
}

/// The language the evaluation text is written in (the report language setting).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportLanguage {
    En,
    Es,
}

impl ReportLanguage {
    /// The language for a code from the settings or the frontend: `en` or `es`.
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "en" => Some(Self::En),
            "es" => Some(Self::Es),
            _ => None,
        }
    }

    /// The language's name, as the sentence that is added to every system prompt writes it.
    pub fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Es => "Spanish",
        }
    }

    /// The code the prompts and the contract use.
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
        }
    }
}

impl Step {
    /// The kind of section this step reads, or `None` for the step that reads the other steps'
    /// justifications instead (adr-013).
    pub fn section_kind(self) -> Option<SectionKind> {
        match self {
            Self::Problem => Some(SectionKind::Problem),
            Self::Objectives => Some(SectionKind::Objectives),
            Self::LiteratureReview => Some(SectionKind::LiteratureReview),
            Self::Methodology => Some(SectionKind::Methodology),
            Self::Results => Some(SectionKind::Results),
            Self::Conclusions => Some(SectionKind::Conclusions),
            Self::Consistency => None,
        }
    }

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
