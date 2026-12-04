//! Research Evaluation Assistant backend. The extraction, evaluation and storage modules are
//! added by product Work Items.

use tauri::Manager;

pub mod commands;
pub mod config;
pub mod embed;
pub mod llm;
pub mod parser;
#[cfg(windows)]
pub mod pdf;
pub mod skill;

/// Builds and runs the Tauri application.
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // The settings database lives in the per-user app data folder.
            let folder = app.path().app_data_dir()?;
            app.manage(config::store::open_settings_store(&folder)?);
            app.manage(commands::evaluation::EvaluationSession::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::settings::validate_api_key,
            commands::settings::save_api_key,
            commands::settings::has_api_key,
            commands::settings::check_stored_api_key,
            commands::consent::consent_accepted,
            commands::consent::accept_consent,
            commands::evaluation::inspect_file,
            commands::evaluation::retry_steps,
            commands::evaluation::estimate_evaluation,
            commands::evaluation::start_evaluation,
            commands::evaluation::get_cost_cap,
            commands::evaluation::set_cost_cap,
            commands::evaluation::cancel_evaluation,
            commands::evaluation::get_report_language,
            commands::evaluation::set_report_language,
            commands::evaluation::get_persist_evaluations,
            commands::evaluation::set_persist_evaluations,
            commands::export::get_report_data,
            commands::export::export_report,
            commands::export::default_report_folder,
            commands::export::check_report_name,
            commands::export::suggest_report_name,
            commands::projects::create_project,
            commands::projects::list_projects,
            commands::projects::rename_project,
            commands::projects::delete_project,
            commands::projects::project_timeline,
            commands::projects::get_revision,
            commands::projects::compare_revisions,
            commands::projects::delete_revision,
            commands::projects::clone_project
        ])
        .run(tauri::generate_context!())
        .expect("failed to run the Research Evaluation Assistant");
}
