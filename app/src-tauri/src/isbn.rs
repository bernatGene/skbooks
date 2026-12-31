use crate::error::{AppError, AppResult};

/// Accepts ISBN-10 and ISBN-13, with or without separators, and returns the ISBN-13 digits.
pub fn normalize(text: &str) -> AppResult<String> {
    let chars: Vec<char> = text
        .chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '-' | '\u{2010}'..='\u{2015}'))
        .collect();

    match chars.len() {
        10 => from_isbn10(&chars),
        13 => from_isbn13(&chars),
        _ => None,
    }
    .ok_or(AppError::InvalidIsbn)
}

fn from_isbn13(chars: &[char]) -> Option<String> {
    let digits = digits(chars)?;
    let is_book = matches!(digits[..3], [9, 7, 8 | 9]);
    (is_book && digits[12] == check_digit13(&digits[..12])).then(|| join(&digits))
}

fn from_isbn10(chars: &[char]) -> Option<String> {
    let body = digits(&chars[..9])?;
    let check = match chars[9] {
        'x' | 'X' => 10,
        c => c.to_digit(10)?,
    };
    let sum: u32 = (2..=10).rev().zip(&body).map(|(w, d)| w * d).sum::<u32>() + check;
    if sum % 11 != 0 {
        return None;
    }

    let mut isbn13 = vec![9, 7, 8];
    isbn13.extend(body);
    isbn13.push(check_digit13(&isbn13));
    Some(join(&isbn13))
}

fn check_digit13(first12: &[u32]) -> u32 {
    let sum: u32 = [1, 3].iter().cycle().zip(first12).map(|(w, d)| w * d).sum();
    (10 - sum % 10) % 10
}

fn digits(chars: &[char]) -> Option<Vec<u32>> {
    chars.iter().map(|c| c.to_digit(10)).collect()
}

fn join(digits: &[u32]) -> String {
    digits.iter().map(u32::to_string).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_isbn13() {
        for text in ["9788499301860", "978-84-9930-186-0", " 978 84 9930 186 0 "] {
            assert_eq!(normalize(text), Ok("9788499301860".into()));
        }
        assert_eq!(normalize("9791032305690"), Ok("9791032305690".into()));
    }

    #[test]
    fn converts_isbn10() {
        assert_eq!(normalize("0-306-40615-2"), Ok("9780306406157".into()));
        assert_eq!(normalize("961-6332-18-X"), normalize("961633218x"));
        assert_eq!(normalize("961-6332-18-X"), Ok("9789616332187".into()));
        assert_eq!(normalize("8613000703"), Ok("9788613000709".into()));
    }

    #[test]
    fn rejects_everything_else() {
        for text in [
            "",
            "hello",
            "9788499301861",
            "0306406153",
            "X306406152",
            "9771234567003",
            "978849930186",
            "97884993018600",
            "٩٧٨٨٤٩٩٣٠١٨٦٠",
        ] {
            assert_eq!(normalize(text), Err(AppError::InvalidIsbn), "{text}");
        }
    }
}
