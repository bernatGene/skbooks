use serde::Serialize;
use specta::Type;

/// Sent to the frontend as `{ code: "..." }`, which translates the code. Details only go to the log.
#[derive(Debug, PartialEq, thiserror::Error, Serialize, Type)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum AppError {
    #[error("not a valid ISBN")]
    InvalidIsbn,
    #[error("another book has this ISBN")]
    IsbnExists,
    #[error("a book needs at least one copy")]
    InvalidCopies,
    #[error("the file is not a supported image")]
    InvalidImage,
    #[error("a required text is empty")]
    Required,
    #[error("the bookcase still has shelves")]
    BookcaseHasShelves,
    #[error("the record does not exist")]
    NotFound,
    #[error("database error: {0}")]
    Database(#[serde(skip)] rusqlite::Error),
    #[error("file error: {0}")]
    File(#[serde(skip)] String),
}

pub type AppResult<T> = Result<T, AppError>;

impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> Self {
        match error {
            rusqlite::Error::QueryReturnedNoRows => Self::NotFound,
            error => Self::Database(error),
        }
    }
}

impl From<std::io::Error> for AppError {
    fn from(error: std::io::Error) -> Self {
        Self::File(error.to_string())
    }
}
