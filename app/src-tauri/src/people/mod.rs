mod name;
#[cfg(test)]
mod tests;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::{
    db::{Name, expect_one},
    error::AppResult,
    text::{optional, required},
};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum PersonKind {
    Person,
    Organization,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PersonFields {
    pub kind: PersonKind,
    pub name: String,
    pub latin_name: Option<String>,
    pub sort_name: String,
    pub birth_year: Option<i32>,
    pub death_year: Option<i32>,
}

pub fn get(conn: &Connection, id: i32) -> AppResult<PersonFields> {
    Ok(conn.query_row(
        "SELECT kind, name, latin_name, sort_name, birth_year, death_year
         FROM person WHERE id = ?1",
        [id],
        |row| {
            Ok(PersonFields {
                kind: row.get::<_, Name<_>>(0)?.0,
                name: row.get(1)?,
                latin_name: row.get(2)?,
                sort_name: row.get(3)?,
                birth_year: row.get(4)?,
                death_year: row.get(5)?,
            })
        },
    )?)
}

/// An edited name shows on all the person's books, and lookups no longer change it.
pub fn update(conn: &Connection, id: i32, person: &PersonFields) -> AppResult<()> {
    let name = required(&person.name)?;
    let latin_name = optional(&person.latin_name);
    expect_one(conn.execute(
        "UPDATE person SET kind = ?2, latin_name = ?4, sort_name = ?5, birth_year = ?6,
             death_year = ?7, updated_at = datetime('now'),
             name_is_manual = name_is_manual OR name <> ?3 OR latin_name IS NOT ?4
                 OR sort_name <> ?5,
             name = ?3
         WHERE id = ?1",
        params![
            id,
            Name(person.kind),
            name,
            latin_name,
            required(&person.sort_name)?,
            person.birth_year,
            person.death_year
        ],
    )?)?;
    add_spelling(conn, id, name)?;
    latin_name.map_or(Ok(()), |name| add_spelling(conn, id, name))
}

/// Finds the person known by this name in any spelling, or creates them.
pub fn find_or_create(conn: &Connection, typed_name: &str) -> AppResult<i32> {
    let typed_name = required(typed_name)?;
    let known: Option<i32> = conn
        .query_row(
            "SELECT person_id FROM person_name WHERE normalized = ?1 ORDER BY person_id LIMIT 1",
            [name::normalize(typed_name)],
            |row| row.get(0),
        )
        .optional()?;

    let id = match known {
        Some(id) => id,
        None => {
            let (display, sort) = name::display_and_sort(typed_name);
            let id = conn.query_row(
                "INSERT INTO person (name, sort_name) VALUES (?1, ?2) RETURNING id",
                [&display, &sort],
                |row| row.get(0),
            )?;
            add_spelling(conn, id, &display)?;
            id
        }
    };
    add_spelling(conn, id, typed_name)?;
    Ok(id)
}

fn add_spelling(conn: &Connection, person_id: i32, spelling: &str) -> AppResult<()> {
    conn.execute(
        "INSERT INTO person_name (person_id, name, normalized) VALUES (?1, ?2, ?3)
         ON CONFLICT DO NOTHING",
        params![person_id, spelling, name::normalize(spelling)],
    )?;
    Ok(())
}
