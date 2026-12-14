//! Local document parsing: extraction, section detection and metrics. Nothing in this module
//! calls the language model (adr-003).

mod blocks;
pub mod chunk;
pub mod docx;
pub mod fingerprint;
pub mod metrics;
pub mod model;
pub mod outline;
pub mod pdf;
pub mod validate;

use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use model::Document;
use outline::OutlineSource;

/// Why a file could not be parsed. Messages never contain the document's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// The file could not be opened or read; the text names the path and the cause.
    Unreadable(String),
    /// The file is not a Word document (not a zip, or it has no `word/document.xml`).
    NotADocx,
    /// The file is not a PDF (it does not start with the PDF header).
    NotAPdf,
    /// The file is neither a PDF nor a Word document.
    Unsupported,
    /// The file is an old binary Word file or a password-protected document (an OLE container).
    LegacyOrProtected,
    /// The file looks like a Word document but its contents could not be read.
    Malformed(String),
    /// The file is damaged or incomplete, so it cannot be read.
    Corrupt,
    /// The file is password-protected or encrypted.
    Encrypted,
    /// The file has no text to evaluate, as a scanned PDF.
    NoText,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(reason) => write!(f, "The file could not be read: {reason}"),
            Self::NotADocx => write!(f, "The file is not a valid Word (.docx) document."),
            Self::NotAPdf => write!(f, "The file is not a valid PDF document."),
            Self::Unsupported => write!(f, "Only PDF and Word (.docx) files can be evaluated."),
            Self::LegacyOrProtected => write!(
                f,
                "The file is an old Word (.doc) file or is protected by a password. \nSave it as an unprotected .docx and try again."
            ),
            Self::Malformed(reason) => write!(f, "The document could not be read: {reason}"),
            Self::Corrupt => write!(f, "The file is damaged or incomplete and cannot be read."),
            Self::Encrypted => write!(
                f,
                "The file is protected by a password. Remove the protection and try again."
            ),
            Self::NoText => write!(
                f,
                "The file has no text to evaluate; it may be a scanned document."
            ),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parses a PDF or a Word document, chosen by what the file contains and not by its name.
pub fn parse_document(path: &Path) -> Result<Document, ParseError> {
    parse_for_outline(path).map(|source| source.document)
}

/// Like [`parse_document`], keeping the lines of the file, from which headings can be chosen.
pub fn parse_for_outline(path: &Path) -> Result<OutlineSource, ParseError> {
    let mut source = parse_by_content(path)?;
    source.document.name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned());
    Ok(source)
}

fn parse_by_content(path: &Path) -> Result<OutlineSource, ParseError> {
    let mut start = [0u8; 8];
    let read = File::open(path)
        .and_then(|mut file| file.read(&mut start))
        .map_err(|error| ParseError::Unreadable(format!("{}: {error}", path.display())))?;
    let start = &start[..read];
    if start.starts_with(b"%PDF-") {
        pdf::read_pdf(path)
    } else if start.starts_with(b"PK") {
        docx::read_docx(path)
    } else if start.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) {
        Err(ParseError::LegacyOrProtected)
    } else {
        Err(ParseError::Unsupported)
    }
}
