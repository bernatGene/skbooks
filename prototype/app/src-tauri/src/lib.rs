use std::sync::Mutex;

use rusqlite::{Connection, params};
use serde::Serialize;
use tauri::{Manager, State};

type Db<'a> = State<'a, Mutex<Connection>>;

#[derive(Serialize)]
struct Scan {
    id: i64,
    code: String,
    source: String,
    scanned_at: String,
}

#[tauri::command]
fn add_scan(db: Db, code: &str, source: &str) -> Result<(), String> {
    db.lock()
        .unwrap()
        .execute(
            "INSERT INTO scans (code, source) VALUES (?1, ?2)",
            params![code, source],
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_scans(db: Db) -> Result<Vec<Scan>, String> {
    let read = |conn: &Connection| -> rusqlite::Result<Vec<Scan>> {
        conn.prepare("SELECT id, code, source, scanned_at FROM scans ORDER BY id DESC")?
            .query_map([], |row| {
                Ok(Scan {
                    id: row.get(0)?,
                    code: row.get(1)?,
                    source: row.get(2)?,
                    scanned_at: row.get(3)?,
                })
            })?
            .collect()
    };
    read(&db.lock().unwrap()).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_scan(db: Db, id: i64) -> Result<(), String> {
    db.lock()
        .unwrap()
        .execute("DELETE FROM scans WHERE id = ?1", [id])
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let conn = Connection::open(dir.join("scans.db"))?;
            conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS scans (
                    id INTEGER PRIMARY KEY,
                    code TEXT NOT NULL,
                    source TEXT NOT NULL CHECK (source IN ('phone', 'webcam')),
                    scanned_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
                )",
            )?;
            app.manage(Mutex::new(conn));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![add_scan, list_scans, delete_scan])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
