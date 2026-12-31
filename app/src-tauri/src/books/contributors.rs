use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::{db::Name, error::AppResult, people};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Author,
    Translator,
    Editor,
    Illustrator,
    Foreword,
    Afterword,
    Other,
}

#[derive(Debug, PartialEq, Serialize, Type)]
pub struct Contributor {
    pub person_id: i32,
    pub name: String,
    pub latin_name: Option<String>,
    pub role: Role,
    pub credited_as: String,
}

/// Without `person_id`, the person is found by name or created.
#[derive(Debug, Clone, Deserialize, Type)]
pub struct ContributorInput {
    pub person_id: Option<i32>,
    pub name: String,
    pub role: Role,
}

pub fn list(conn: &Connection, book_id: i32) -> AppResult<Vec<Contributor>> {
    Ok(conn
        .prepare(
            "SELECT person.id, name, latin_name, role, credited_as
             FROM contribution JOIN person ON person.id = person_id
             WHERE book_id = ?1 ORDER BY contribution.position",
        )?
        .query_map([book_id], |row| {
            Ok(Contributor {
                person_id: row.get(0)?,
                name: row.get(1)?,
                latin_name: row.get(2)?,
                role: row.get::<_, Name<_>>(3)?.0,
                credited_as: row.get(4)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?)
}

/// Replaces the people of a book and returns whether anything changed.
/// A person repeated in the same role counts once.
pub fn save(conn: &Connection, book_id: i32, inputs: &[ContributorInput]) -> AppResult<bool> {
    let old = list(conn, book_id)?;
    let mut new: Vec<(i32, Role, String)> = vec![];
    for input in inputs {
        let person_id = match input.person_id {
            Some(id) => people::get(conn, id).map(|_| id)?,
            None => people::find_or_create(conn, &input.name)?,
        };
        if new
            .iter()
            .any(|(id, role, _)| (*id, *role) == (person_id, input.role))
        {
            continue;
        }
        let credited_as = old
            .iter()
            .find(|c| (c.person_id, c.role) == (person_id, input.role))
            .map_or(input.name.trim(), |c| &c.credited_as);
        new.push((person_id, input.role, credited_as.to_owned()));
    }

    let unchanged = old
        .iter()
        .map(|c| (c.person_id, c.role))
        .eq(new.iter().map(|(id, role, _)| (*id, *role)));
    if unchanged {
        return Ok(false);
    }

    conn.execute("DELETE FROM contribution WHERE book_id = ?1", [book_id])?;
    let mut insert = conn.prepare(
        "INSERT INTO contribution (book_id, person_id, role, position, credited_as)
         VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;
    for (position, (person_id, role, credited_as)) in new.iter().enumerate() {
        insert.execute(params![
            book_id,
            person_id,
            Name(role),
            position as i64,
            credited_as
        ])?;
    }
    Ok(true)
}
