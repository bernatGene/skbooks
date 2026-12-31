use serde::Serialize;
use specta::Type;

/// Sent to the frontend as `{ code: "..." }`, which translates the code.
#[derive(Debug, PartialEq, thiserror::Error, Serialize, Type)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum AppError {
    #[error("not a valid ISBN")]
    InvalidIsbn,
}

pub type AppResult<T> = Result<T, AppError>;
