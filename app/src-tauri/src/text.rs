use crate::error::{AppError, AppResult};

pub fn required(text: &str) -> AppResult<&str> {
    let text = text.trim();
    (!text.is_empty()).then_some(text).ok_or(AppError::Required)
}
