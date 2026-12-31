use super::*;
use crate::{db::in_memory, error::AppError};

#[test]
fn links_spellings_of_the_same_name() {
    let conn = in_memory();
    let id = find_or_create(&conn, "Rulfo, Juan").unwrap();
    assert_eq!(find_or_create(&conn, "juan rulfo"), Ok(id));
    assert_ne!(find_or_create(&conn, "J. Rulfo"), Ok(id));
    assert_eq!(get(&conn, id).unwrap().name, "Juan Rulfo");
    assert_eq!(find_or_create(&conn, " "), Err(AppError::Required));
}

#[test]
fn an_edited_person_is_found_by_old_and_new_names() {
    let conn = in_memory();
    let id = find_or_create(&conn, "Chejov").unwrap();
    let edited = PersonFields {
        kind: PersonKind::Person,
        name: "Антон Чехов".into(),
        latin_name: Some("Anton Chekhov".into()),
        sort_name: "Chekhov, Anton".into(),
        birth_year: Some(1860),
        death_year: Some(1904),
    };
    update(&conn, id, &edited).unwrap();

    assert_eq!(get(&conn, id), Ok(edited));
    for name in ["Chejov", "Чехов, Антон", "Chekhov, Anton"] {
        assert_eq!(find_or_create(&conn, name), Ok(id), "{name}");
    }
    assert!(is_manual(&conn, id));
}

#[test]
fn only_name_edits_make_the_name_manual() {
    let conn = in_memory();
    let id = find_or_create(&conn, "Institut d'Estudis Catalans").unwrap();
    let mut person = get(&conn, id).unwrap();
    person.kind = PersonKind::Organization;
    update(&conn, id, &person).unwrap();
    assert!(!is_manual(&conn, id));

    person.sort_name = person.name.clone();
    update(&conn, id, &person).unwrap();
    assert!(is_manual(&conn, id));
    assert_eq!(update(&conn, 9, &person), Err(AppError::NotFound));
}

fn is_manual(conn: &Connection, id: i32) -> bool {
    conn.query_row(
        "SELECT name_is_manual FROM person WHERE id = ?1",
        [id],
        |r| r.get(0),
    )
    .unwrap()
}
