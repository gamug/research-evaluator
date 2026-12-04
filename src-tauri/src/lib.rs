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
            let store = config::store::open_settings_store(&folder)?;
            // A job that was running when the application closed cannot continue: its text was
            // only in memory. Mark it so the window shows a retry, not an eternal "indexing".
            let _ =
                config::revision_text::fail_unfinished(&store, config::index_worker::INTERRUPTED);
            let model = commands::indexing::model_folder(app.handle());
            let query_model = model.clone();
            let worker = config::index_worker::IndexWorker::start(
                store.clone(),
                Box::new(move || {
                    embed::onnx::OnnxEmbedder::load(&model).map(|loaded| {
                        std::sync::Arc::new(loaded) as std::sync::Arc<dyn embed::Embedder>
                    })
                }),
                std::sync::Arc::new(commands::indexing::TauriObserver::new(app.handle().clone())),
            );
            let session = commands::evaluation::EvaluationSession::default();
            session.set_indexer(worker.handle());
            app.manage(store);
            app.manage(session);
            app.manage(worker);
            app.manage(config::change_report::ReportLock::default());
            app.manage(config::rag::AskLock::default());
            app.manage(std::sync::Arc::new(config::rag::QueryEmbedder::new(
                Box::new(move || {
                    embed::onnx::OnnxEmbedder::load(&query_model).map(|loaded| {
                        std::sync::Arc::new(loaded) as std::sync::Arc<dyn embed::Embedder>
                    })
                }),
            )));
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
            commands::projects::list_revisions,
            commands::projects::get_revision,
            commands::projects::compare_revisions,
            commands::projects::delete_revision,
            commands::projects::move_revision,
            commands::projects::rename_revision,
            commands::projects::clone_project,
            commands::indexing::project_index_state,
            commands::indexing::retry_index,
            commands::projects::index_revision_from_file,
            commands::change_reports::estimate_change_reports,
            commands::change_reports::list_change_reports,
            commands::change_reports::write_change_reports,
            commands::projects::ask_revision,
            commands::projects::chat_history,
            commands::projects::clear_chat
        ])
        .run(tauri::generate_context!())
        .expect("failed to run the Research Evaluation Assistant");
}
