//! Checks a file before it is evaluated and says why it cannot be, in words the user can act on.
//! The kind of file comes from its first bytes, never from its name. Nothing here calls the
//! language model.

use std::fs;
use std::path::Path;

use super::model::FileKind;
use super::{parse_document, ParseError};

/// The largest file that is scanned for an encryption entry, as in the parsers.
const MAX_SCAN_BYTES: u64 = 64 * 1024 * 1024;

/// Returns the kind of `path` when it can be evaluated.
///
/// Errors: `Unsupported` (not a PDF or Word file), `Encrypted` (password-protected PDF, or an OLE
/// container, which is a protected or old Word file), `Corrupt` (damaged or truncated) and
/// `NoText` (no text layer, as a scan).
pub fn validate_file(path: &Path) -> Result<FileKind, ParseError> {
    let unreadable =
        |error: std::io::Error| ParseError::Unreadable(format!("{}: {error}", path.display()));
    // A file over the limit is not read here; the parser refuses it as too large.
    let size = fs::metadata(path).map_err(unreadable)?.len();
    if size <= MAX_SCAN_BYTES {
        let bytes = fs::read(path).map_err(unreadable)?;
        if bytes.starts_with(b"%PDF-") && has_encrypt_entry(&bytes) {
            return Err(ParseError::Encrypted);
        }
    }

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

/// Whether the bytes hold an `/Encrypt` trailer entry: the name followed by a reference
/// (`/Encrypt 12 0 R`) or a dictionary (`/Encrypt <<`). Text that only mentions the word, as in a
/// paper about PDF security, does not match.
fn has_encrypt_entry(bytes: &[u8]) -> bool {
    const KEY: &[u8] = b"/Encrypt";
    bytes.windows(KEY.len()).enumerate().any(|(at, window)| {
        if window != KEY {
            return false;
        }
        let rest = &bytes[at + KEY.len()..bytes.len().min(at + KEY.len() + 24)];
        let rest = std::str::from_utf8(rest).unwrap_or_default().trim_start();
        let mut parts = rest.split_whitespace();
        let is_reference = parts
            .next()
            .is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()))
            && parts
                .next()
                .is_some_and(|g| g.bytes().all(|b| b.is_ascii_digit()))
            && parts.next().is_some_and(|r| r.starts_with('R'));
        is_reference || rest.starts_with("<<")
    })
}
