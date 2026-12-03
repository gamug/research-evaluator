//! Commands for the evaluation flow. `inspect_file` checks a file locally, before anything is
//! sent to the model.

use std::path::Path;

use crate::parser::model::FileKind;
use crate::parser::validate::validate_file;

/// The kind of file as the frontend names it, or the reason it cannot be evaluated.
pub fn inspect_file_with(path: &Path) -> Result<&'static str, String> {
    validate_file(path)
        .map(|kind| match kind {
            FileKind::Pdf => "pdf",
            FileKind::Docx => "docx",
        })
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn inspect_file(path: String) -> Result<String, String> {
    inspect_file_with(Path::new(&path)).map(str::to_owned)
}
