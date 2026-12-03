//! Checks a file before it is evaluated and says why it cannot be, in words the user can act on.
//! The kind of file comes from its first bytes, never from its name. Nothing here calls the
//! language model.

use std::fs;
use std::path::Path;

use super::model::FileKind;
use super::{parse_document, ParseError};

/// Returns the kind of `path` when it can be evaluated.
///
/// Errors: `Unsupported` (not a PDF or Word file), `Encrypted` (password-protected PDF, or an OLE
/// container, which is a protected or old Word file), `Corrupt` (damaged or truncated) and
/// `NoText` (no text layer, as a scan).
pub fn validate_file(path: &Path) -> Result<FileKind, ParseError> {
    let bytes = fs::read(path)
        .map_err(|error| ParseError::Unreadable(format!("{}: {error}", path.display())))?;
    // An encrypted PDF names its /Encrypt dictionary in the trailer, so look for it before the
    // extractor fails on it with a misleading "damaged" error.
    if bytes.starts_with(b"%PDF-") && contains(&bytes, b"/Encrypt") {
        return Err(ParseError::Encrypted);
    }
    drop(bytes);

    match parse_document(path) {
        Ok(document) if document.paragraphs.is_empty() && document.sections.is_empty() => {
            Err(ParseError::NoText)
        }
        Ok(document) => Ok(document.source),
        Err(ParseError::LegacyOrProtected) => Err(ParseError::Encrypted),
        Err(ParseError::NotAPdf | ParseError::NotADocx | ParseError::Malformed(_)) => {
            Err(ParseError::Corrupt)
        }
        Err(other) => Err(other),
    }
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}
