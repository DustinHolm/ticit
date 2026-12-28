#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use database::Database;
use tauri::{Builder, generate_context, generate_handler};
use ticit::database;

use crate::commands::{
    all_entries_for_day, completions, delete_entry, durations_for_day, edit_entry, get_day_mark,
    get_settings, init, mark_day, new_entry, simple_time_for_day, take_break, total_work_in_week,
    update_settings,
};

pub mod commands;

fn main() {
    Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            use tauri::Manager;
            let path = app
                .path()
                .app_data_dir()
                .ok()
                .and_then(|it| it.to_str().map(|s| s.to_string()))
                .ok_or("No path given".to_string())?;
            app.manage(Database::new(&path)?);
            Ok(())
        })
        .invoke_handler(generate_handler![
            new_entry,
            edit_entry,
            delete_entry,
            take_break,
            all_entries_for_day,
            durations_for_day,
            simple_time_for_day,
            total_work_in_week,
            completions,
            get_settings,
            update_settings,
            mark_day,
            get_day_mark,
            init
        ])
        .run(generate_context!())
        .expect("Error while running tauri application.");
}
