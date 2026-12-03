//! Research Evaluation Assistant backend. The extraction, evaluation and storage modules are
//! added by product Work Items.

pub mod llm;

/// Builds and runs the Tauri application.
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("failed to run the Research Evaluation Assistant");
}
