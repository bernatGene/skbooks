mod contributors;
mod fields;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use rusqlite::{Connection, params};
use serde::Serialize;
use specta::Type;

pub use contributors::{Contributor, ContributorInput};
pub use fields::BookFields;

use crate::{
    db::{Json, expect_one},
    error::{AppError, AppResult},
    isbn,
    shelves::{self, Placement},
};

const MANUAL: &str = "manual";

/// Where the value of each field came from.
type FieldSources = BTreeMap<String, String>;

#[derive(Debug, PartialEq, Serialize, Type)]
pub struct Book {
    pub id: i32,
    pub fields: BookFields,
    pub contributors: Vec<Contributor>,
    pub shelf_id: Option<i32>,
    /// File name inside the covers folder
    pub cover: Option<String>,
    pub field_sources: FieldSources,
}

#[derive(Debug, PartialEq, Serialize, Type)]
pub struct BookSummary {
    pub id: i32,
    pub title: String,
    pub authors: Vec<String>,
    pub isbn13: Option<String>,
    pub year: Option<i32>,
    pub copies: i32,
    pub shelf_id: Option<i32>,
    pub cover: Option<String>,
}

pub fn get(conn: &Connection, id: i32) -> AppResult<Book> {
    let contributors = contributors::list(conn, id)?;
    Ok(
        conn.query_row("SELECT * FROM book WHERE id = ?1", [id], |row| {
            Ok(Book {
                id,
                fields: BookFields::from_row(row)?,
                contributors,
                shelf_id: row.get("shelf_id")?,
                cover: row.get("cover")?,
                field_sources: row.get::<_, Json<_>>("field_sources")?.0,
            })
        })?,
    )
}

pub fn list(conn: &Connection) -> AppResult<Vec<BookSummary>> {
    summaries(conn, "ORDER BY id DESC", [])
}

pub fn with_isbn(conn: &Connection, text: &str) -> AppResult<Vec<BookSummary>> {
    summaries(
        conn,
        "WHERE isbn13 = ?1 ORDER BY id",
        [isbn::normalize(text)?],
    )
}

/// Fails with `IsbnExists` on a repeated ISBN, unless the user said it is a different book.
pub fn create(
    conn: &Connection,
    fields: &BookFields,
    people: &[ContributorInput],
    shelf_id: Option<i32>,
    allow_repeated_isbn: bool,
) -> AppResult<i32> {
    let fields = fields.cleaned()?;
    if let Some(isbn13) = &fields.isbn13
        && !allow_repeated_isbn
        && !with_isbn(conn, isbn13)?.is_empty()
    {
        return Err(AppError::IsbnExists);
    }

    let id = conn.query_row(
        "INSERT INTO book (title) VALUES (?1) RETURNING id",
        [&fields.title],
        |row| row.get(0),
    )?;
    fields.save(conn, id)?;
    let mut manual = fields.changed_from(None);
    if contributors::save(conn, id, people)? {
        manual.push("contributors".into());
    }
    mark_manual(conn, id, manual)?;
    shelves::move_books(
        conn,
        &[Placement {
            book_id: id,
            shelf_id,
        }],
    )?;
    Ok(id)
}

/// Fields that change become manual, so lookups leave them alone.
pub fn update(
    conn: &Connection,
    id: i32,
    fields: &BookFields,
    people: &[ContributorInput],
) -> AppResult<()> {
    let old = get(conn, id)?;
    let fields = fields.cleaned()?;
    fields.save(conn, id)?;
    let mut manual = fields.changed_from(Some(&old.fields));
    if contributors::save(conn, id, people)? {
        manual.push("contributors".into());
    }
    mark_manual(conn, id, manual)
}

pub fn add_copy(conn: &Connection, id: i32) -> AppResult<()> {
    expect_one(conn.execute(
        "UPDATE book SET copies = copies + 1, updated_at = datetime('now') WHERE id = ?1",
        [id],
    )?)
}

/// Returns the name of its cover file, to be removed once the deletion is saved.
pub fn delete(conn: &Connection, id: i32) -> AppResult<Option<String>> {
    Ok(conn.query_row(
        "DELETE FROM book WHERE id = ?1 RETURNING cover",
        [id],
        |row| row.get(0),
    )?)
}

fn mark_manual(conn: &Connection, id: i32, fields: Vec<String>) -> AppResult<()> {
    let mut sources = conn.query_row(
        "SELECT field_sources FROM book WHERE id = ?1",
        [id],
        |row| Ok(row.get::<_, Json<FieldSources>>(0)?.0),
    )?;
    sources.extend(fields.into_iter().map(|field| (field, MANUAL.to_owned())));
    expect_one(conn.execute(
        "UPDATE book SET field_sources = ?2 WHERE id = ?1",
        params![id, Json(sources)],
    )?)
}

fn summaries(
    conn: &Connection,
    filter: &str,
    params: impl rusqlite::Params,
) -> AppResult<Vec<BookSummary>> {
    Ok(conn
        .prepare(&format!(
            "SELECT id, title, isbn13, year, copies, shelf_id, cover,
                 (SELECT json_group_array(name ORDER BY contribution.position)
                  FROM contribution JOIN person ON person.id = person_id
                  WHERE book_id = book.id AND role = 'author') AS authors
             FROM book {filter}"
        ))?
        .query_map(params, |row| {
            Ok(BookSummary {
                id: row.get("id")?,
                title: row.get("title")?,
                authors: row.get::<_, Json<_>>("authors")?.0,
                isbn13: row.get("isbn13")?,
                year: row.get("year")?,
                copies: row.get("copies")?,
                shelf_id: row.get("shelf_id")?,
                cover: row.get("cover")?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?)
}
