use super::{contributors::Role, fields::Category, *};
use crate::{db::in_memory, people};

fn titled(title: &str) -> BookFields {
    BookFields {
        isbn13: None,
        issn: None,
        title: title.into(),
        subtitle: None,
        category: None,
        publisher: None,
        year: None,
        languages: vec![],
        original_title: None,
        original_language: None,
        pages: None,
        series: None,
        series_number: None,
        volume: None,
        description: None,
        notes: None,
        copies: 1,
    }
}

fn person(name: &str, role: Role) -> ContributorInput {
    ContributorInput {
        person_id: None,
        name: name.into(),
        role,
    }
}

fn sources(conn: &Connection, id: i32) -> Vec<String> {
    get(conn, id).unwrap().field_sources.into_keys().collect()
}

#[test]
fn a_title_is_enough() {
    let conn = in_memory();
    let id = create(&conn, &titled(" Galjot "), &[], None, false).unwrap();
    let book = get(&conn, id).unwrap();
    assert_eq!(book.fields, titled("Galjot"));
    assert_eq!(sources(&conn, id), ["title"]);
    assert_eq!(
        create(&conn, &titled(" "), &[], None, false),
        Err(AppError::Required)
    );
}

#[test]
fn stores_every_field() {
    let conn = in_memory();
    let fields = BookFields {
        isbn13: Some("9789616332187".into()),
        issn: Some("0037-2501".into()),
        title: "Преступление и наказание".into(),
        subtitle: Some("Роман".into()),
        category: Some(Category::LiteraryTheory),
        publisher: Some("Edicions 62".into()),
        year: Some(1866),
        languages: vec!["ru".into(), "ca".into()],
        original_title: Some("Преступление".into()),
        original_language: Some("ru".into()),
        pages: Some(600),
        series: Some("L'Alzina".into()),
        series_number: Some("XIII".into()),
        volume: Some("380-412".into()),
        description: Some("Una\nnovel·la".into()),
        notes: Some("Regal".into()),
        copies: 2,
    };
    let id = create(&conn, &fields, &[], None, false).unwrap();
    assert_eq!(get(&conn, id).unwrap().fields, fields);
    assert!(!sources(&conn, id).contains(&"notes".into()));
}

#[test]
fn a_repeated_isbn_offers_both_choices() {
    let conn = in_memory();
    let galjot = BookFields {
        isbn13: Some("961-6332-18-X".into()),
        ..titled("Galjot")
    };
    let id = create(&conn, &galjot, &[], None, false).unwrap();
    assert_eq!(
        create(&conn, &galjot, &[], None, false),
        Err(AppError::IsbnExists)
    );
    assert_eq!(with_isbn(&conn, "9789616332187").unwrap()[0].id, id);

    add_copy(&conn, id).unwrap();
    assert_eq!(get(&conn, id).unwrap().fields.copies, 2);

    let duras = BookFields {
        title: "Duras".into(),
        ..galjot
    };
    create(&conn, &duras, &[], None, true).unwrap();
    assert_eq!(with_isbn(&conn, "961633218X").unwrap().len(), 2);
}

#[test]
fn rejects_bad_values() {
    let conn = in_memory();
    let bad_isbn = BookFields {
        isbn13: Some("9788499301861".into()),
        ..titled("Book")
    };
    assert_eq!(
        create(&conn, &bad_isbn, &[], None, false),
        Err(AppError::InvalidIsbn)
    );
    let no_copies = BookFields {
        copies: 0,
        ..titled("Book")
    };
    assert_eq!(
        create(&conn, &no_copies, &[], None, false),
        Err(AppError::InvalidCopies)
    );
    assert_eq!(
        create(&conn, &titled("Book"), &[], Some(9), false),
        Err(AppError::NotFound)
    );
}

#[test]
fn only_edited_fields_become_manual() {
    let conn = in_memory();
    let id = create(
        &conn,
        &titled("Boox"),
        &[person("Kiš", Role::Author)],
        None,
        false,
    )
    .unwrap();
    conn.execute(
        r#"UPDATE book SET publisher = 'Google', year = 1990, field_sources =
           '{"title": "google", "publisher": "google", "year": "google", "contributors": "bne"}'"#,
        [],
    )
    .unwrap();

    let mut book = get(&conn, id).unwrap();
    book.fields.title = "Book".into();
    book.fields.publisher = Some(" ".into());
    update(&conn, id, &book.fields, &[person("Kiš", Role::Author)]).unwrap();

    let book = get(&conn, id).unwrap();
    assert_eq!(book.fields.publisher, None);
    let expected = [
        ("title", "manual"),
        ("publisher", "manual"),
        ("year", "google"),
        ("contributors", "bne"),
    ];
    assert_eq!(
        book.field_sources,
        expected.map(|(k, v)| (k.into(), v.into())).into()
    );
}

#[test]
fn people_are_shared_between_books_and_keep_their_order() {
    let conn = in_memory();
    let authors = [
        person("Rulfo, Juan", Role::Author),
        person("Danilo Kiš", Role::Author),
        person("juan rulfo", Role::Author),
        person("Juan Rulfo", Role::Foreword),
    ];
    let first = create(&conn, &titled("One"), &authors, None, false).unwrap();
    let second = create(&conn, &titled("Two"), &authors[1..2], None, false).unwrap();

    let people = get(&conn, first).unwrap().contributors;
    let names: Vec<_> = people.iter().map(|c| (c.name.as_str(), c.role)).collect();
    assert_eq!(
        names,
        [
            ("Juan Rulfo", Role::Author),
            ("Danilo Kiš", Role::Author),
            ("Juan Rulfo", Role::Foreword),
        ]
    );
    assert_eq!(people[0].credited_as, "Rulfo, Juan");
    assert_eq!(
        people[1].person_id,
        get(&conn, second).unwrap().contributors[0].person_id
    );
    assert_eq!(
        list(&conn).unwrap()[1].authors,
        ["Juan Rulfo", "Danilo Kiš"]
    );
}

#[test]
fn renaming_a_person_shows_on_the_book_and_keeps_the_credit() {
    let conn = in_memory();
    let id = create(
        &conn,
        &titled("One"),
        &[person("D. Kis", Role::Author)],
        None,
        false,
    )
    .unwrap();
    let person_id = get(&conn, id).unwrap().contributors[0].person_id;
    let mut kis = people::get(&conn, person_id).unwrap();
    kis.name = "Danilo Kiš".into();
    people::update(&conn, person_id, &kis).unwrap();

    let input = ContributorInput {
        person_id: Some(person_id),
        ..person("Danilo Kiš", Role::Author)
    };
    let translator = person("Someone Else", Role::Translator);
    update(&conn, id, &titled("One"), &[input, translator]).unwrap();
    let contributor = &get(&conn, id).unwrap().contributors[0];
    assert_eq!(contributor.name, "Danilo Kiš");
    assert_eq!(contributor.credited_as, "D. Kis");
}

#[test]
fn deletes_a_book() {
    let conn = in_memory();
    let id = create(
        &conn,
        &titled("One"),
        &[person("Kiš", Role::Author)],
        None,
        false,
    )
    .unwrap();
    delete(&conn, id).unwrap();
    assert_eq!(get(&conn, id), Err(AppError::NotFound));
    assert_eq!(delete(&conn, id), Err(AppError::NotFound));
    assert_eq!(list(&conn), Ok(vec![]));
}
