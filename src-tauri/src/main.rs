#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{fs, io::Write, path::PathBuf};
use tauri::{AppHandle, Manager};

fn data_file(app: &AppHandle) -> Result<PathBuf, String> {
    let mut dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("app data path: {e}"))?;
    fs::create_dir_all(&dir).map_err(|e| format!("create app data directory: {e}"))?;
    dir.push("roshan-planner.json");
    Ok(dir)
}

#[tauri::command]
fn load_planner_data(app: AppHandle) -> Result<Option<String>, String> {
    let path = data_file(&app)?;
    let backup = path.with_extension("json.previous");

    // Recover the last complete snapshot if Windows was shut down while a save
    // was being committed.
    if !path.exists() && backup.exists() {
        fs::rename(&backup, &path)
            .map_err(|e| format!("recover previous planner data: {e}"))?;
    }

    if !path.exists() {
        return Ok(None);
    }

    let content = fs::read_to_string(path)
        .map_err(|e| format!("read planner data: {e}"))?;
    Ok(Some(content))
}

#[tauri::command]
fn save_planner_data(app: AppHandle, payload: String) -> Result<(), String> {
    if payload.len() > 25 * 1024 * 1024 {
        return Err("Planner data exceeds the 25 MB safety limit".into());
    }

    let path = data_file(&app)?;
    let temp = path.with_extension("json.pending");
    let backup = path.with_extension("json.previous");

    // Flush a complete temporary snapshot before replacing the previous one.
    let mut file = fs::File::create(&temp)
        .map_err(|e| format!("create temporary planner data: {e}"))?;
    file.write_all(payload.as_bytes())
        .map_err(|e| format!("write planner data: {e}"))?;
    file.sync_all()
        .map_err(|e| format!("flush planner data: {e}"))?;
    drop(file);

    if path.exists() {
        if backup.exists() {
            fs::remove_file(&backup)
                .map_err(|e| format!("remove stale planner backup: {e}"))?;
        }
        fs::rename(&path, &backup)
            .map_err(|e| format!("preserve previous planner data: {e}"))?;
    }

    if let Err(error) = fs::rename(&temp, &path) {
        if backup.exists() {
            let _ = fs::rename(&backup, &path);
        }
        let _ = fs::remove_file(&temp);
        return Err(format!("commit planner data: {error}"));
    }

    if backup.exists() {
        let _ = fs::remove_file(backup);
    }
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![load_planner_data, save_planner_data])
        .run(tauri::generate_context!())
        .expect("error while running Roshan desktop application");
}
