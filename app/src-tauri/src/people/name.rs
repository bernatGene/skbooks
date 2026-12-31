use any_ascii::any_ascii;

/// Splits what was typed into the name to show and the name to sort by.
/// "García Márquez, Gabriel" says where the surname starts; otherwise it is the last word.
pub fn display_and_sort(text: &str) -> (String, String) {
    let (display, sort) = match text.split_once(',') {
        Some((surname, given)) if !surname.trim().is_empty() && !given.trim().is_empty() => (
            format!("{} {}", given.trim(), surname.trim()),
            format!("{}, {}", surname.trim(), given.trim()),
        ),
        _ => (text.trim().to_owned(), surname_first(text.trim())),
    };
    let sort = if is_latin(&sort) {
        sort
    } else {
        any_ascii(&sort)
    };
    (display, sort)
}

/// The same for every order, case, accent and script of a name.
pub fn normalize(name: &str) -> String {
    let plain = any_ascii(&name.to_lowercase().replace("l·l", "ll")).to_lowercase();
    let mut words: Vec<&str> = plain
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    words.sort_unstable();
    words.join(" ")
}

fn surname_first(name: &str) -> String {
    name.rsplit_once(char::is_whitespace)
        .map(|(given, surname)| format!("{surname}, {}", given.trim_end()))
        .unwrap_or_else(|| name.to_owned())
}

fn is_latin(text: &str) -> bool {
    text.chars()
        .filter(|c| c.is_alphabetic())
        .all(|c| matches!(c, '\0'..='\u{24F}' | '\u{1E00}'..='\u{1EFF}'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_surname() {
        for (typed, display, sort) in [
            ("Danilo Kiš", "Danilo Kiš", "Kiš, Danilo"),
            ("Rulfo, Juan", "Juan Rulfo", "Rulfo, Juan"),
            (
                "García Márquez, Gabriel",
                "Gabriel García Márquez",
                "García Márquez, Gabriel",
            ),
            ("Homer", "Homer", "Homer"),
            ("Антон Чехов", "Антон Чехов", "Chekhov, Anton"),
        ] {
            assert_eq!(display_and_sort(typed), (display.into(), sort.into()));
        }
    }

    #[test]
    fn normalizes_order_case_accents_and_script() {
        assert_eq!(normalize("Rulfo, Juan"), normalize("JUAN RULFO"));
        assert_eq!(normalize("Malkoč"), normalize("Malkoc"));
        assert_eq!(normalize("Tolstói"), normalize("Tolstoi"));
        assert_eq!(normalize("Gal·la"), "galla");
        assert_eq!(normalize("Достоевский"), "dostoevskiy");
        assert_ne!(normalize("J. Rulfo"), normalize("Juan Rulfo"));
    }
}
