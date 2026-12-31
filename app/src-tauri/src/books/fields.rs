use rusqlite::{Connection, Row, named_params};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use specta::Type;

use crate::{
    db::{Json, Name, expect_one},
    error::{AppError, AppResult},
    isbn,
    text::{optional, required},
};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Fiction,
    Poetry,
    Theatre,
    Essay,
    LiteraryTheory,
    Reference,
    Magazine,
    Cookbook,
    Children,
    Art,
    Other,
}

/// What the user can type about a book.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct BookFields {
    pub isbn13: Option<String>,
    pub issn: Option<String>,
    pub title: String,
    pub subtitle: Option<String>,
    pub category: Option<Category>,
    pub publisher: Option<String>,
    pub year: Option<i32>,
    /// ISO codes, main one first
    pub languages: Vec<String>,
    pub original_title: Option<String>,
    pub original_language: Option<String>,
    pub pages: Option<i32>,
    pub series: Option<String>,
    pub series_number: Option<String>,
    pub volume: Option<String>,
    pub description: Option<String>,
    pub notes: Option<String>,
    pub copies: i32,
}

/// These only ever come from the user, so their source is not recorded.
const PERSONAL: [&str; 2] = ["notes", "copies"];

impl BookFields {
    /// Trims texts, turns blank ones into nothing and converts the ISBN.
    pub fn cleaned(&self) -> AppResult<Self> {
        if self.copies < 1 {
            return Err(AppError::InvalidCopies);
        }
        let text = |value| optional(value).map(str::to_owned);
        Ok(Self {
            isbn13: optional(&self.isbn13).map(isbn::normalize).transpose()?,
            issn: text(&self.issn),
            title: required(&self.title)?.to_owned(),
            subtitle: text(&self.subtitle),
            category: self.category,
            publisher: text(&self.publisher),
            year: self.year,
            languages: self.languages.clone(),
            original_title: text(&self.original_title),
            original_language: text(&self.original_language),
            pages: self.pages,
            series: text(&self.series),
            series_number: text(&self.series_number),
            volume: text(&self.volume),
            description: text(&self.description),
            notes: text(&self.notes),
            copies: self.copies,
        })
    }

    /// Names of the fields that differ. With no `other`, the ones that are filled in.
    pub fn changed_from(&self, other: Option<&Self>) -> Vec<String> {
        let other = other.map(Self::to_map).unwrap_or_default();
        self.to_map()
            .into_iter()
            .filter(|(field, _)| !PERSONAL.contains(&field.as_str()))
            .filter(|(field, value)| match other.get(field) {
                Some(old) => old != value,
                None => !value.is_null() && value.as_array().is_none_or(|list| !list.is_empty()),
            })
            .map(|(field, _)| field)
            .collect()
    }

    fn to_map(&self) -> Map<String, Value> {
        match serde_json::to_value(self) {
            Ok(Value::Object(map)) => map,
            _ => unreachable!("a struct with string keys is always an object"),
        }
    }

    pub fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            isbn13: row.get("isbn13")?,
            issn: row.get("issn")?,
            title: row.get("title")?,
            subtitle: row.get("subtitle")?,
            category: row.get::<_, Option<Name<_>>>("category")?.map(|c| c.0),
            publisher: row.get("publisher")?,
            year: row.get("year")?,
            languages: row.get::<_, Json<_>>("languages")?.0,
            original_title: row.get("original_title")?,
            original_language: row.get("original_language")?,
            pages: row.get("pages")?,
            series: row.get("series")?,
            series_number: row.get("series_number")?,
            volume: row.get("volume")?,
            description: row.get("description")?,
            notes: row.get("notes")?,
            copies: row.get("copies")?,
        })
    }

    pub fn save(&self, conn: &Connection, id: i32) -> AppResult<()> {
        expect_one(conn.execute(
            "UPDATE book SET isbn13 = :isbn13, issn = :issn, title = :title, subtitle = :subtitle,
                 category = :category, publisher = :publisher, year = :year,
                 languages = :languages, original_title = :original_title,
                 original_language = :original_language, pages = :pages, series = :series,
                 series_number = :series_number, volume = :volume, description = :description,
                 notes = :notes, copies = :copies, updated_at = datetime('now')
             WHERE id = :id",
            named_params! {
                ":id": id,
                ":isbn13": self.isbn13,
                ":issn": self.issn,
                ":title": self.title,
                ":subtitle": self.subtitle,
                ":category": self.category.map(Name),
                ":publisher": self.publisher,
                ":year": self.year,
                ":languages": Json(&self.languages),
                ":original_title": self.original_title,
                ":original_language": self.original_language,
                ":pages": self.pages,
                ":series": self.series,
                ":series_number": self.series_number,
                ":volume": self.volume,
                ":description": self.description,
                ":notes": self.notes,
                ":copies": self.copies,
            },
        )?)
    }
}
