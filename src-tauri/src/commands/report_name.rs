//! The file name of an exported report: the rules a name must follow, the `.pdf` extension that
//! is added when it is missing, and a suggested name that never collides with a file that is
//! already in the folder.

use std::path::{Path, PathBuf};

/// What the export answers when the file exists and the user has not agreed to replace it. The
/// interface compares with this text to ask the question.
pub const FILE_EXISTS: &str = "The file already exists.";

const EXTENSION: &str = ".pdf";
const MAX_NAME_CHARS: usize = 120;
const INVALID: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
const RESERVED: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// The name with `.pdf` at its end, or the reason it cannot be a file name. A name that already
/// ends in `.pdf` (in any case) keeps one; any other ending, such as `.docx`, gets `.pdf` after it.
pub fn normalize_report_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Enter a file name.".to_owned());
    }
    if name.contains(['/', '\\']) {
        return Err(
            "The file name cannot contain a folder; choose the folder separately.".to_owned(),
        );
    }
    if let Some(bad) = name.chars().find(|c| INVALID.contains(c) || c.is_control()) {
        return Err(format!(
            "The file name cannot contain {}.",
            if bad.is_control() {
                "control characters".to_owned()
            } else {
                format!("the character {bad}")
            }
        ));
    }
    let stem = match name.len().checked_sub(EXTENSION.len()) {
        Some(at) if name.is_char_boundary(at) && name[at..].eq_ignore_ascii_case(EXTENSION) => {
            &name[..at]
        }
        _ => name,
    };
    if stem.trim().is_empty() {
        return Err("Enter a file name before .pdf.".to_owned());
    }
    if stem.ends_with(['.', ' ']) {
        return Err("The file name cannot end with a dot or a space.".to_owned());
    }
    let first_part = stem.split('.').next().unwrap_or(stem).trim_end();
    if RESERVED
        .iter()
        .any(|reserved| first_part.eq_ignore_ascii_case(reserved))
    {
        return Err(format!(
            "{} is a reserved name in Windows; choose another.",
            first_part.to_uppercase()
        ));
    }
    let full = format!("{stem}{EXTENSION}");
    if full.chars().count() > MAX_NAME_CHARS {
        return Err(format!(
            "The file name is too long: use at most {MAX_NAME_CHARS} characters, including .pdf."
        ));
    }
    Ok(full)
}

/// `report_YYYY_MM_DD.pdf`, or with `_2`, `_3` and so on when a file of that name is already in
/// `folder`. The date is the user's local date, given by the caller.
pub fn suggest_report_name(folder: &Path, year: i32, month: u32, day: u32) -> String {
    let base = format!("report_{year:04}_{month:02}_{day:02}");
    let first = format!("{base}{EXTENSION}");
    if !folder.join(&first).exists() {
        return first;
    }
    // A folder cannot hold this many reports of one day; the bound only keeps the loop finite.
    (2..10_000)
        .map(|n| format!("{base}_{n}{EXTENSION}"))
        .find(|name| !folder.join(name).exists())
        .unwrap_or(first)
}

/// The full path for `file_name` in `folder`. Refuses a bad name, and an existing file unless
/// `overwrite` is true. The folder itself is checked when the report is written.
pub fn resolve_destination(
    folder: &Path,
    file_name: &str,
    overwrite: bool,
) -> Result<PathBuf, String> {
    let name = normalize_report_name(file_name)?;
    let destination = folder.join(name);
    if !overwrite && destination.exists() {
        return Err(FILE_EXISTS.to_owned());
    }
    Ok(destination)
}
