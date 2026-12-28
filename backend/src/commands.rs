use tauri::{AppHandle, Manager, State};
use time::{Date, Duration, OffsetDateTime, UtcDateTime};

use ticit::entry::{ExistingEntry, NewEntry};
use ticit::settings::Settings;
use ticit::simple_time::SimpleTime;
use ticit::{completions::ordered_completions, database::Database};
use ticit::{daily_summary::DailySummary, weekly_data::weekly_summary};

#[tauri::command]
pub fn init(app: AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or("cannot find main window")?;
    window.show().map_err(|err| err.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn new_entry(entry: NewEntry, db: State<Database>) -> Result<(), String> {
    db.create(entry)
}

#[tauri::command]
pub fn edit_entry(entry: ExistingEntry, db: State<Database>) -> Result<(), String> {
    db.update(entry)
}

#[tauri::command]
pub fn delete_entry(entry: ExistingEntry, db: State<Database>) -> Result<(), String> {
    db.delete(entry)
}

#[tauri::command]
pub fn take_break(time: OffsetDateTime, db: State<Database>) -> Result<(), String> {
    let entry = NewEntry::new_break(&time);

    db.create(entry)
}

#[tauri::command]
pub fn all_entries_for_day(day: Date, db: State<Database>) -> Result<Vec<ExistingEntry>, String> {
    db.read_all_for_day(&day)
}

#[tauri::command]
pub fn durations_for_day(day: Date, db: State<Database>) -> Result<Vec<DailySummary>, String> {
    let mut entries = db.read_all_for_day(&day)?;
    let settings = db.read_settings()?;

    DailySummary::from_entries(&settings.smoothing, &mut entries)
}

#[tauri::command]
pub fn simple_time_for_day(day: Date, db: State<Database>) -> Result<SimpleTime, String> {
    let mut entries = db.read_all_for_day(&day)?;
    let settings = db.read_settings()?;

    SimpleTime::from_entries(&settings.smoothing, &mut entries)
}

#[tauri::command]
pub fn total_work_in_week(day: Date, db: State<Database>) -> Result<Duration, String> {
    let settings = db.read_settings()?;
    weekly_summary(&settings.smoothing, |d| db.read_all_for_day(&d), day)
}

#[tauri::command]
pub fn completions(db: State<Database>) -> Result<Vec<String>, String> {
    let day = UtcDateTime::now().date();

    Ok(ordered_completions(|d| db.read_all_for_day(&d), day, 14))
}

#[tauri::command]
pub fn get_settings(db: State<Database>) -> Result<Settings, String> {
    db.read_settings()
}

#[tauri::command]
pub fn update_settings(settings: Settings, db: State<Database>) -> Result<(), String> {
    db.update_settings(&settings)
}

#[tauri::command]
pub fn mark_day(state: bool, day: Date, db: State<Database>) -> Result<(), String> {
    db.update_day(&day, state)
}

#[tauri::command]
pub fn get_day_mark(day: Date, db: State<Database>) -> Result<Option<bool>, String> {
    db.read_day(&day)
}
