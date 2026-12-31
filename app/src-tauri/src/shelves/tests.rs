use super::*;
use crate::db::in_memory;

fn add_book(conn: &Connection) -> i32 {
    conn.query_row(
        "INSERT INTO book (title) VALUES ('Book') RETURNING id",
        [],
        |row| row.get(0),
    )
    .unwrap()
}

fn place(book_id: i32, shelf_id: Option<i32>) -> Placement {
    Placement { book_id, shelf_id }
}

fn shelves(conn: &Connection) -> Vec<(i32, i32)> {
    list(conn)
        .unwrap()
        .iter()
        .flat_map(|b| b.shelves.iter().map(|s| (s.number, s.id)))
        .collect()
}

fn counts(conn: &Connection) -> Vec<i32> {
    list(conn)
        .unwrap()
        .iter()
        .flat_map(|b| b.shelves.iter().map(|s| s.book_count))
        .collect()
}

#[test]
fn creates_renames_and_orders_bookcases() {
    let conn = in_memory();
    let hall = create_bookcase(&conn, "Passadís").unwrap();
    let study = create_bookcase(&conn, " Despatx ").unwrap();
    rename_bookcase(&conn, study, "Despatx 2").unwrap();
    order_bookcases(&conn, &[study, hall]).unwrap();

    let names: Vec<_> = list(&conn).unwrap().into_iter().map(|b| b.name).collect();
    assert_eq!(names, ["Despatx 2", "Passadís"]);
}

#[test]
fn shelves_are_numbered_by_their_order() {
    let conn = in_memory();
    let bookcase = create_bookcase(&conn, "A").unwrap();
    let other = create_bookcase(&conn, "B").unwrap();
    let [a, b, c] = [bookcase; 3].map(|id| create_shelf(&conn, id).unwrap());
    let d = create_shelf(&conn, other).unwrap();
    assert_eq!(shelves(&conn), [(1, a), (2, b), (3, c), (1, d)]);

    order_shelves(&conn, &[c, a, b]).unwrap();
    assert_eq!(shelves(&conn), [(1, c), (2, a), (3, b), (1, d)]);

    delete_shelf(&conn, a).unwrap();
    assert_eq!(shelves(&conn), [(1, c), (2, b), (1, d)]);
}

#[test]
fn names_cannot_be_blank() {
    let conn = in_memory();
    let bookcase = create_bookcase(&conn, "A").unwrap();
    assert_eq!(create_bookcase(&conn, " "), Err(AppError::Required));
    assert_eq!(
        rename_bookcase(&conn, bookcase, ""),
        Err(AppError::Required)
    );
}

#[test]
fn missing_records_are_reported() {
    let conn = in_memory();
    assert_eq!(rename_bookcase(&conn, 9, "A"), Err(AppError::NotFound));
    assert_eq!(delete_bookcase(&conn, 9), Err(AppError::NotFound));
    assert_eq!(create_shelf(&conn, 9), Err(AppError::NotFound));
    assert_eq!(delete_shelf(&conn, 9), Err(AppError::NotFound));
    assert_eq!(
        move_books(&conn, &[place(9, None)]),
        Err(AppError::NotFound)
    );

    let book = add_book(&conn);
    assert_eq!(
        move_books(&conn, &[place(book, Some(9))]),
        Err(AppError::NotFound)
    );
}

#[test]
fn deleting_a_shelf_unplaces_its_books() {
    let conn = in_memory();
    let bookcase = create_bookcase(&conn, "A").unwrap();
    let shelf = create_shelf(&conn, bookcase).unwrap();
    let book = add_book(&conn);
    move_books(&conn, &[place(book, Some(shelf))]).unwrap();

    assert_eq!(
        delete_bookcase(&conn, bookcase),
        Err(AppError::BookcaseHasShelves)
    );
    delete_shelf(&conn, shelf).unwrap();
    delete_bookcase(&conn, bookcase).unwrap();
    assert_eq!(
        move_books(&conn, &[place(book, None)]),
        Ok(vec![place(book, None)])
    );
}

#[test]
fn moving_updates_counts_and_can_be_undone() {
    let conn = in_memory();
    let bookcase = create_bookcase(&conn, "A").unwrap();
    let one = create_shelf(&conn, bookcase).unwrap();
    let two = create_shelf(&conn, bookcase).unwrap();
    let (a, b) = (add_book(&conn), add_book(&conn));
    assert_eq!(counts(&conn), [0, 0]);

    move_books(&conn, &[place(a, Some(one))]).unwrap();
    assert_eq!(counts(&conn), [1, 0]);

    let before = move_books(&conn, &[place(a, Some(two)), place(b, Some(two))]).unwrap();
    assert_eq!(counts(&conn), [0, 2]);

    move_books(&conn, &before).unwrap();
    assert_eq!(counts(&conn), [1, 0]);
    assert_eq!(before, [place(a, Some(one)), place(b, None)]);
}
