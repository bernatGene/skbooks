use crate::{error::AppResult, isbn};

#[tauri::command]
#[specta::specta]
pub fn normalize_isbn(text: &str) -> AppResult<String> {
    isbn::normalize(text)
}
