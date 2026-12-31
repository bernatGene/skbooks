use tauri::State;

use crate::{
    db::Db,
    error::AppResult,
    isbn,
    shelves::{self, Bookcase, Placement},
};

#[tauri::command]
#[specta::specta]
pub fn normalize_isbn(text: &str) -> AppResult<String> {
    isbn::normalize(text)
}

#[tauri::command]
#[specta::specta]
pub async fn list_bookcases(db: State<'_, Db>) -> AppResult<Vec<Bookcase>> {
    db.run(shelves::list).await
}

#[tauri::command]
#[specta::specta]
pub async fn create_bookcase(db: State<'_, Db>, name: String) -> AppResult<i32> {
    db.run(move |conn| shelves::create_bookcase(conn, &name))
        .await
}

#[tauri::command]
#[specta::specta]
pub async fn rename_bookcase(db: State<'_, Db>, id: i32, name: String) -> AppResult<()> {
    db.run(move |conn| shelves::rename_bookcase(conn, id, &name))
        .await
}

#[tauri::command]
#[specta::specta]
pub async fn order_bookcases(db: State<'_, Db>, ids: Vec<i32>) -> AppResult<()> {
    db.run(move |conn| shelves::order_bookcases(conn, &ids))
        .await
}

#[tauri::command]
#[specta::specta]
pub async fn delete_bookcase(db: State<'_, Db>, id: i32) -> AppResult<()> {
    db.run(move |conn| shelves::delete_bookcase(conn, id)).await
}

#[tauri::command]
#[specta::specta]
pub async fn create_shelf(db: State<'_, Db>, bookcase_id: i32, name: String) -> AppResult<i32> {
    db.run(move |conn| shelves::create_shelf(conn, bookcase_id, &name))
        .await
}

#[tauri::command]
#[specta::specta]
pub async fn rename_shelf(db: State<'_, Db>, id: i32, name: String) -> AppResult<()> {
    db.run(move |conn| shelves::rename_shelf(conn, id, &name))
        .await
}

#[tauri::command]
#[specta::specta]
pub async fn order_shelves(db: State<'_, Db>, ids: Vec<i32>) -> AppResult<()> {
    db.run(move |conn| shelves::order_shelves(conn, &ids)).await
}

#[tauri::command]
#[specta::specta]
pub async fn delete_shelf(db: State<'_, Db>, id: i32) -> AppResult<()> {
    db.run(move |conn| shelves::delete_shelf(conn, id)).await
}

#[tauri::command]
#[specta::specta]
pub async fn move_books(
    db: State<'_, Db>,
    placements: Vec<Placement>,
) -> AppResult<Vec<Placement>> {
    db.run(move |conn| shelves::move_books(conn, &placements))
        .await
}
