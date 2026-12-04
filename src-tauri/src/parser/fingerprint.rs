//! Content fingerprints (FR-021, adr-016): a SHA-256 of the whole normalized text and one per
//! detected section. They tell whether two files hold the same content and which sections
//! changed. Only hashes leave this module, never text (adr-014).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::model::{Document, SectionKind, SectionPresence};

/// The fingerprint of a document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fingerprint {
    /// SHA-256 (hex) of the normalized body text.
    pub whole: String,
    /// SHA-256 (hex) of each found section, by section key (`problem`, `objectives`, ...). When
    /// a kind appears twice, the first one is used, as the evaluation does.
    pub sections: BTreeMap<String, String>,
}

/// The stable key of a section kind, used in stored fingerprints. `Other` has none.
pub fn section_key(kind: SectionKind) -> Option<&'static str> {
    Some(match kind {
        SectionKind::Problem => "problem",
        SectionKind::Objectives => "objectives",
        SectionKind::LiteratureReview => "literature_review",
        SectionKind::Methodology => "methodology",
        SectionKind::Results => "results",
        SectionKind::Conclusions => "conclusions",
        SectionKind::Other => return None,
    })
}

/// Lowercase, with every run of whitespace as one space, so a different layout, case or file
/// format of the same words gives the same text.
pub fn normalize(text: &str) -> String {
    text.split_whitespace()
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

fn sha256_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Fingerprints `document`. The whole hash covers the body paragraphs, joined, so how a parser
/// splits them does not matter.
pub fn fingerprint(document: &Document) -> Fingerprint {
    let whole = sha256_hex(&normalize(&document.paragraphs.join(" ")));
    let mut sections = BTreeMap::new();
    for section in &document.sections {
        if let Some(key) = section_key(section.kind) {
            // The text of a kind is every section of it joined, as the evaluation reads it.
            sections.entry(key.to_owned()).or_insert_with(|| {
                match document.section(section.kind) {
                    SectionPresence::Found(joined) => sha256_hex(&normalize(&joined.text)),
                    SectionPresence::NotFound => sha256_hex(""),
                }
            });
        }
    }
    Fingerprint { whole, sections }
}
