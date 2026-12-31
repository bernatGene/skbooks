use tauri::State;

use crate::{
    books::{self, Book, BookFields, BookSummary, ContributorInput},
    covers::Covers,
    db::Db,
    error::AppResult,
    isbn,
    people::{self, PersonFields},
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

#[tauri::command]
#[specta::specta]
pub async fn list_books(db: State<'_, Db>) -> AppResult<Vec<BookSummary>> {
    db.run(books::list).await
}

#[tauri::command]
#[specta::specta]
pub async fn books_with_isbn(db: State<'_, Db>, isbn: String) -> AppResult<Vec<BookSummary>> {
    db.run(move |conn| books::with_isbn(conn, &isbn)).await
}

#[tauri::command]
#[specta::specta]
pub async fn get_book(db: State<'_, Db>, id: i32) -> AppResult<Book> {
    db.run(move |conn| books::get(conn, id)).await
}

#[tauri::command]
#[specta::specta]
pub async fn create_book(
    db: State<'_, Db>,
    fields: BookFields,
    contributors: Vec<ContributorInput>,
    shelf_id: Option<i32>,
    allow_repeated_isbn: bool,
) -> AppResult<i32> {
    db.run(move |conn| books::create(conn, &fields, &contributors, shelf_id, allow_repeated_isbn))
        .await
}

#[tauri::command]
#[specta::specta]
pub async fn update_book(
    db: State<'_, Db>,
    id: i32,
    fields: BookFields,
    contributors: Vec<ContributorInput>,
) -> AppResult<()> {
    db.run(move |conn| books::update(conn, id, &fields, &contributors))
        .await
}

#[tauri::command]
#[specta::specta]
pub async fn add_copy(db: State<'_, Db>, book_id: i32) -> AppResult<()> {
    db.run(move |conn| books::add_copy(conn, book_id)).await
}

#[tauri::command]
#[specta::specta]
pub async fn delete_book(db: State<'_, Db>, covers: State<'_, Covers>, id: i32) -> AppResult<()> {
    let cover = db.run(move |conn| books::delete(conn, id)).await?;
    cover.iter().for_each(|name| covers.remove(name));
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn set_cover(
    db: State<'_, Db>,
    covers: State<'_, Covers>,
    book_id: i32,
    image: Vec<u8>,
) -> AppResult<()> {
    covers.set(&db, book_id, image).await
}

#[tauri::command]
#[specta::specta]
pub async fn get_person(db: State<'_, Db>, id: i32) -> AppResult<PersonFields> {
    db.run(move |conn| people::get(conn, id)).await
}

#[tauri::command]
#[specta::specta]
pub async fn update_person(db: State<'_, Db>, id: i32, person: PersonFields) -> AppResult<()> {
    db.run(move |conn| people::update(conn, id, &person)).await
}
