//! Research Evaluation Assistant backend. The extraction, evaluation and storage modules are
//! added by product Work Items.

use tauri::Manager;

pub mod commands;
pub mod config;
pub mod llm;

/// Builds and runs the Tauri application.
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // The settings database lives in the per-user app data folder.
            let folder = app.path().app_data_dir()?;
            std::fs::create_dir_all(&folder)?;
            app.manage(config::store::Store::open(&folder.join("settings.db"))?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::settings::validate_api_key,
            commands::settings::save_api_key,
            commands::settings::has_api_key,
            commands::settings::check_stored_api_key,
            commands::consent::consent_accepted,
            commands::consent::accept_consent
        ])
        .run(tauri::generate_context!())
        .expect("failed to run the Research Evaluation Assistant");
}
