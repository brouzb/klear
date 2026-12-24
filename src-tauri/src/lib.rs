mod commands;
mod hasher;
mod metadata;
mod models;
mod policy;
mod ranker;
mod scanner;
mod state;
mod undo;

use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::start_scan,
            commands::update_scan_policy,
            commands::stop_scan_early,
            commands::refresh_results,
            commands::cancel_scan,
            commands::trash_files,
            commands::undo_last_trash,
            commands::open_file,
            commands::reveal_in_explorer
        ])
        .run(tauri::generate_context!())
        .expect("error while running Klear");
}

#[cfg(test)]
mod tests;