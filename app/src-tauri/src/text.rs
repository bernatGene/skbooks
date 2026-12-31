use crate::error::{AppError, AppResult};

pub fn required(text: &str) -> AppResult<&str> {
    let text = text.trim();
    (!text.is_empty()).then_some(text).ok_or(AppError::Required)
}

/// Blank text counts as no text.
pub fn optional(text: &Option<String>) -> Option<&str> {
    text.as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
}
