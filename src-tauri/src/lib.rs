//! Research Evaluation Assistant backend. The extraction, evaluation and storage modules are
//! added by product Work Items.

pub mod commands;
pub mod config;
pub mod llm;

/// Builds and runs the Tauri application.
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::settings::validate_api_key,
            commands::settings::save_api_key,
            commands::settings::has_api_key,
            commands::settings::check_stored_api_key
        ])
        .run(tauri::generate_context!())
        .expect("failed to run the Research Evaluation Assistant");
}
