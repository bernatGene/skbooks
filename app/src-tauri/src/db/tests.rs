use rusqlite::{Connection, params};

use super::{Db, MIGRATIONS, in_memory};
use crate::error::AppError;

fn add_book(conn: &Connection, title: &str, isbn13: Option<&str>) -> i64 {
    conn.execute(
        "INSERT INTO book (title, isbn13) VALUES (?1, ?2)",
        params![title, isbn13],
    )
    .unwrap();
    conn.last_insert_rowid()
}

fn add_person(conn: &Connection, name: &str) -> i64 {
    conn.execute(
        "INSERT INTO person (name, sort_name) VALUES (?1, ?1)",
        [name],
    )
    .unwrap();
    conn.last_insert_rowid()
}

fn add_shelf(conn: &Connection) -> i64 {
    conn.execute_batch(
        "INSERT INTO bookcase (id, name, position) VALUES (1, 'Despatx 2', 0);
         INSERT INTO shelf (id, bookcase_id, position) VALUES (1, 1, 0);",
    )
    .unwrap();
    1
}

fn count(conn: &Connection, table: &str) -> i64 {
    conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}

#[test]
fn migrations_are_valid() {
    MIGRATIONS.validate().unwrap();
}

#[test]
fn isbn_can_be_missing_or_repeated() {
    let conn = in_memory();
    add_book(&conn, "No ISBN", None);
    add_book(&conn, "Also none", None);
    add_book(&conn, "Galjot", Some("9789616332187"));
    add_book(&conn, "Duras", Some("9789616332187"));
    assert_eq!(count(&conn, "book"), 4);

    for isbn in ["961633218X", "978961633218X"] {
        let result = conn.execute(
            "INSERT INTO book (title, isbn13) VALUES ('Bad', ?1)",
            [isbn],
        );
        assert!(result.is_err(), "{isbn}");
    }
}

#[test]
fn title_is_required() {
    let conn = in_memory();
    assert!(
        conn.execute("INSERT INTO book (title) VALUES (' ')", [])
            .is_err()
    );
    assert!(
        conn.execute("INSERT INTO book (year) VALUES (2000)", [])
            .is_err()
    );
}

#[test]
fn a_book_has_at_least_one_copy() {
    let conn = in_memory();
    let book = add_book(&conn, "Book", None);
    let copies: i64 = conn
        .query_row("SELECT copies FROM book WHERE id = ?1", [book], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(copies, 1);
    assert!(conn.execute("UPDATE book SET copies = 0", []).is_err());
}

#[test]
fn people_with_books_cannot_be_deleted() {
    let conn = in_memory();
    let book = add_book(&conn, "Pedro Páramo", None);
    let person = add_person(&conn, "Juan Rulfo");
    let contribute = "INSERT INTO contribution (book_id, person_id, role, position, credited_as)
                      VALUES (?1, ?2, ?3, 0, 'Rulfo, Juan')";
    conn.execute(contribute, params![book, person, "author"])
        .unwrap();
    conn.execute(contribute, params![book, person, "foreword"])
        .unwrap();
    assert!(
        conn.execute(contribute, params![book, person, "author"])
            .is_err()
    );

    assert!(conn.execute("DELETE FROM person", []).is_err());
    conn.execute("DELETE FROM book", []).unwrap();
    assert_eq!(count(&conn, "contribution"), 0);
    conn.execute("DELETE FROM person", []).unwrap();
}

#[test]
fn two_people_may_share_a_name() {
    let conn = in_memory();
    for _ in 0..2 {
        let person = add_person(&conn, "Stephen King");
        let add_name = "INSERT INTO person_name (person_id, name, normalized)
                        VALUES (?1, 'Stephen King', 'king stephen')";
        conn.execute(add_name, [person]).unwrap();
        assert!(conn.execute(add_name, [person]).is_err());
    }
    conn.execute("DELETE FROM person", []).unwrap();
    assert_eq!(count(&conn, "person_name"), 0);
}

#[test]
fn deleting_a_shelf_keeps_its_books() {
    let conn = in_memory();
    let shelf = add_shelf(&conn);
    let book = add_book(&conn, "Book", None);
    conn.execute("UPDATE book SET shelf_id = ?1 WHERE id = ?2", [shelf, book])
        .unwrap();

    assert!(conn.execute("DELETE FROM bookcase", []).is_err());
    conn.execute("DELETE FROM shelf", []).unwrap();
    let shelf: Option<i64> = conn
        .query_row("SELECT shelf_id FROM book WHERE id = ?1", [book], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(shelf, None);
    conn.execute("DELETE FROM bookcase", []).unwrap();
}

#[test]
fn a_file_keeps_its_data_when_reopened() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("library.db");
    let titles = [
        "El col·leccionista",
        "דרור משעני",
        "Преступление и наказание",
        "Ångström",
    ];

    let db = Db::open(&path).unwrap();
    for title in titles {
        add_book(&db.0.lock().unwrap(), title, None);
    }
    drop(db);

    let db = Db::open(&path).unwrap();
    let conn = db.0.lock().unwrap();
    let found: Vec<String> = conn
        .prepare("SELECT title FROM book ORDER BY id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(found, titles);
}

#[test]
fn numbering_shelves_keeps_books_in_place() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("library.db");
    let mut conn = Connection::open(&path).unwrap();
    MIGRATIONS.to_version(&mut conn, 1).unwrap();
    conn.execute_batch(
        "INSERT INTO bookcase (id, name, position) VALUES (1, 'A', 0);
         INSERT INTO shelf (id, bookcase_id, name, position) VALUES (7, 1, 'Dalt', 0);
         INSERT INTO book (title, shelf_id) VALUES ('Book', 7);",
    )
    .unwrap();
    drop(conn);

    let db = Db::open(&path).unwrap();
    let shelf: i64 =
        db.0.lock()
            .unwrap()
            .query_row("SELECT shelf_id FROM book", [], |r| r.get(0))
            .unwrap();
    assert_eq!(shelf, 7);
}

#[test]
fn a_file_from_a_newer_version_is_refused_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("library.db");
    let db = Db::open(&path).unwrap();
    db.0.lock()
        .unwrap()
        .pragma_update(None, "user_version", 99)
        .unwrap();
    drop(db);

    let before = std::fs::read(&path).unwrap();
    assert!(Db::open(&path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

#[test]
fn a_failed_operation_changes_nothing() {
    let db = Db(std::sync::Arc::new(std::sync::Mutex::new(in_memory())));
    let result = tauri::async_runtime::block_on(db.run(|conn| {
        add_book(conn, "Book", None);
        Err::<(), _>(AppError::InvalidIsbn)
    }));
    assert_eq!(result, Err(AppError::InvalidIsbn));
    assert_eq!(count(&db.0.lock().unwrap(), "book"), 0);
}
