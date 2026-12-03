//! The result schema rejects anything the contract forbids, and every step has a versioned
//! prompt shipped with the skill.

use research_evaluator_lib::skill::schema::{load_prompt, SchemaError, StepResult};
use research_evaluator_lib::skill::Step;

const VALID: &str = r#"{
  "score": 3.5,
  "justification": "Clear but narrow.",
  "evidence": ["the problem is stated"],
  "recommendations": ["state the gap"]
}"#;

#[test]
fn parse_accepts_a_valid_result() {
    let result = StepResult::parse(VALID).unwrap();
    assert_eq!(result.score, 3.5);
    assert_eq!(result.justification, "Clear but narrow.");
    assert_eq!(result.evidence, vec!["the problem is stated"]);
    assert_eq!(result.recommendations, vec!["state the gap"]);
}

#[test]
fn parse_accepts_the_bounds_and_whitespace_around_the_json() {
    for score in ["0", "5", "0.0", "5.0"] {
        let json = format!(
            "\n  {{\"score\": {score}, \"justification\": \"ok\", \"evidence\": [\"q\"], \"recommendations\": []}}\n"
        );
        assert!(StepResult::parse(&json).is_ok(), "{score}");
    }
}

#[test]
fn parse_rejects_a_score_above_5() {
    let json = VALID.replace("3.5", "5.1");
    assert_eq!(StepResult::parse(&json), Err(SchemaError::ScoreOutOfRange));
}

#[test]
fn parse_rejects_a_negative_score() {
    let json = VALID.replace("3.5", "-0.5");
    assert_eq!(StepResult::parse(&json), Err(SchemaError::ScoreOutOfRange));
}

#[test]
fn parse_rejects_missing_evidence() {
    let missing = r#"{"score":3,"justification":"x","recommendations":[]}"#;
    assert!(matches!(
        StepResult::parse(missing),
        Err(SchemaError::Invalid(_))
    ));
    let empty = VALID.replace("[\"the problem is stated\"]", "[]");
    assert_eq!(StepResult::parse(&empty), Err(SchemaError::MissingEvidence));
    let blank = VALID.replace("the problem is stated", "  ");
    assert_eq!(StepResult::parse(&blank), Err(SchemaError::MissingEvidence));
}

#[test]
fn parse_rejects_an_empty_justification_and_blank_recommendations() {
    let json = VALID.replace("Clear but narrow.", "");
    assert_eq!(
        StepResult::parse(&json),
        Err(SchemaError::EmptyJustification)
    );
    let json = VALID.replace("state the gap", "");
    assert_eq!(StepResult::parse(&json), Err(SchemaError::BlankItem));
}

#[test]
fn parse_rejects_extra_fields_prose_and_fences() {
    let extra = VALID.replace("\"score\"", "\"extra\": 1, \"score\"");
    assert!(matches!(
        StepResult::parse(&extra),
        Err(SchemaError::Invalid(_))
    ));
    assert!(matches!(
        StepResult::parse(&format!("Here you go: {VALID}")),
        Err(SchemaError::Invalid(_))
    ));
    assert!(matches!(
        StepResult::parse(&format!("```json\n{VALID}\n```")),
        Err(SchemaError::Invalid(_))
    ));
    assert!(matches!(
        StepResult::parse("{\"score\": \"high\"}"),
        Err(SchemaError::Invalid(_))
    ));
}

#[test]
fn a_schema_error_never_echoes_the_model_output() {
    let error = StepResult::parse("SECRET-DOCUMENT-TEXT {").unwrap_err();
    assert!(!error.to_string().contains("SECRET-DOCUMENT-TEXT"));
}

#[test]
fn every_step_has_a_versioned_prompt() {
    assert_eq!(Step::ALL.len(), 7);
    for step in Step::ALL {
        let prompt = load_prompt(step);
        assert!(
            !prompt.version.is_empty()
                && prompt.version.split('.').all(|p| p.parse::<u32>().is_ok()),
            "{step:?}: {:?}",
            prompt.version
        );
        assert!(
            prompt.body.contains("Output Format"),
            "{step:?} has no output format"
        );
        assert!(
            !prompt.body.starts_with("version:"),
            "the version line is not part of the body"
        );
    }
}

#[test]
fn step_keys_match_the_contract_names() {
    let keys: Vec<&str> = Step::ALL.iter().map(|s| s.key()).collect();
    assert_eq!(
        keys,
        [
            "problem",
            "objectives",
            "literature",
            "methodology",
            "results",
            "conclusions",
            "consistency"
        ]
    );
}

#[test]
fn every_prompt_names_its_own_step_and_the_report_language() {
    for step in Step::ALL {
        let body = load_prompt(step).body;
        assert!(body.contains("{report_language}"), "{step:?}");
        assert!(
            body.contains(&format!("\"step\": \"{}\"", step.key())),
            "{step:?}"
        );
    }
}
