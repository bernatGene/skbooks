#[cfg(test)]
mod tests;

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::{
    db::expect_one,
    error::{AppError, AppResult},
    text::required,
};

#[derive(Debug, PartialEq, Serialize, Type)]
pub struct Bookcase {
    pub id: i32,
    pub name: String,
    pub shelves: Vec<Shelf>,
}

#[derive(Debug, PartialEq, Serialize, Type)]
pub struct Shelf {
    pub id: i32,
    pub name: String,
    pub book_count: i32,
}

/// Where a book belongs. No shelf means it is still to be placed.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
pub struct Placement {
    pub book_id: i32,
    pub shelf_id: Option<i32>,
}

pub fn list(conn: &Connection) -> AppResult<Vec<Bookcase>> {
    let mut bookcases = conn
        .prepare("SELECT id, name FROM bookcase ORDER BY position, id")?
        .query_map([], |row| {
            Ok(Bookcase {
                id: row.get(0)?,
                name: row.get(1)?,
                shelves: vec![],
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    let mut shelves = conn.prepare(
        "SELECT id, name, (SELECT count(*) FROM book WHERE shelf_id = shelf.id)
         FROM shelf WHERE bookcase_id = ?1 ORDER BY position, id",
    )?;
    for bookcase in &mut bookcases {
        bookcase.shelves = shelves
            .query_map([bookcase.id], |row| {
                Ok(Shelf {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    book_count: row.get(2)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
    }
    Ok(bookcases)
}

pub fn create_bookcase(conn: &Connection, name: &str) -> AppResult<i32> {
    Ok(conn.query_row(
        "INSERT INTO bookcase (name, position)
         SELECT ?1, coalesce(max(position) + 1, 0) FROM bookcase RETURNING id",
        [required(name)?],
        |row| row.get(0),
    )?)
}

pub fn rename_bookcase(conn: &Connection, id: i32, name: &str) -> AppResult<()> {
    expect_one(conn.execute(
        "UPDATE bookcase SET name = ?2 WHERE id = ?1",
        params![id, required(name)?],
    )?)
}

/// `ids` are all the bookcases in their new order.
pub fn order_bookcases(conn: &Connection, ids: &[i32]) -> AppResult<()> {
    let mut update = conn.prepare("UPDATE bookcase SET position = ?2 WHERE id = ?1")?;
    ids.iter()
        .enumerate()
        .try_for_each(|(position, id)| expect_one(update.execute(params![id, position as i64])?))
}

pub fn delete_bookcase(conn: &Connection, id: i32) -> AppResult<()> {
    let has_shelves: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM shelf WHERE bookcase_id = ?1)",
        [id],
        |row| row.get(0),
    )?;
    if has_shelves {
        return Err(AppError::BookcaseHasShelves);
    }
    expect_one(conn.execute("DELETE FROM bookcase WHERE id = ?1", [id])?)
}

pub fn create_shelf(conn: &Connection, bookcase_id: i32, name: &str) -> AppResult<i32> {
    Ok(conn.query_row(
        "INSERT INTO shelf (bookcase_id, name, position)
         SELECT id, ?2, (SELECT coalesce(max(position) + 1, 0) FROM shelf WHERE bookcase_id = ?1)
         FROM bookcase WHERE id = ?1 RETURNING id",
        params![bookcase_id, required(name)?],
        |row| row.get(0),
    )?)
}

pub fn rename_shelf(conn: &Connection, id: i32, name: &str) -> AppResult<()> {
    expect_one(conn.execute(
        "UPDATE shelf SET name = ?2 WHERE id = ?1",
        params![id, required(name)?],
    )?)
}

/// `ids` are all the shelves of one bookcase in their new order.
pub fn order_shelves(conn: &Connection, ids: &[i32]) -> AppResult<()> {
    let mut update = conn.prepare("UPDATE shelf SET position = ?2 WHERE id = ?1")?;
    ids.iter()
        .enumerate()
        .try_for_each(|(position, id)| expect_one(update.execute(params![id, position as i64])?))
}

/// The books on it stay in the library, not placed.
pub fn delete_shelf(conn: &Connection, id: i32) -> AppResult<()> {
    expect_one(conn.execute("DELETE FROM shelf WHERE id = ?1", [id])?)
}

/// Returns where the books were, so passing the result back undoes the move.
pub fn move_books(conn: &Connection, placements: &[Placement]) -> AppResult<Vec<Placement>> {
    let mut current = conn.prepare("SELECT shelf_id FROM book WHERE id = ?1")?;
    let mut shelf_exists = conn.prepare("SELECT 1 FROM shelf WHERE id = ?1")?;
    let mut update =
        conn.prepare("UPDATE book SET shelf_id = ?2, updated_at = datetime('now') WHERE id = ?1")?;

    placements
        .iter()
        .map(|&Placement { book_id, shelf_id }| {
            let previous = current.query_row([book_id], |row| row.get(0))?;
            if let Some(shelf_id) = shelf_id
                && !shelf_exists.exists([shelf_id])?
            {
                return Err(AppError::NotFound);
            }
            update.execute(params![book_id, shelf_id])?;
            Ok(Placement {
                book_id,
                shelf_id: previous,
            })
        })
        .collect()
}
