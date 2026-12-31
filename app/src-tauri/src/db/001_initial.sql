CREATE TABLE bookcase (
    id       INTEGER PRIMARY KEY,
    name     TEXT NOT NULL,
    position INTEGER NOT NULL
) STRICT;

CREATE TABLE shelf (
    id          INTEGER PRIMARY KEY,
    bookcase_id INTEGER NOT NULL REFERENCES bookcase ON DELETE RESTRICT,
    name        TEXT NOT NULL,
    position    INTEGER NOT NULL
) STRICT;
CREATE INDEX shelf_bookcase ON shelf (bookcase_id);

CREATE TABLE book (
    id                INTEGER PRIMARY KEY,
    -- Not unique: publishers do reuse ISBNs
    isbn13            TEXT CHECK (length(isbn13) = 13 AND isbn13 NOT GLOB '*[^0-9]*'),
    issn              TEXT,
    title             TEXT NOT NULL CHECK (trim(title) <> ''),
    subtitle          TEXT,
    category          TEXT CHECK (category IN (
                          'fiction', 'poetry', 'theatre', 'essay', 'literary_theory', 'reference',
                          'magazine', 'cookbook', 'children', 'art', 'other')),
    publisher         TEXT,
    year              INTEGER,
    languages         TEXT NOT NULL DEFAULT '[]' CHECK (json_type(languages) = 'array'),
    original_title    TEXT,
    original_language TEXT,
    pages             INTEGER,
    series            TEXT,
    series_number     TEXT,
    volume            TEXT,
    description       TEXT,
    cover             TEXT,
    notes             TEXT,
    copies            INTEGER NOT NULL DEFAULT 1 CHECK (copies >= 1),
    shelf_id          INTEGER REFERENCES shelf ON DELETE SET NULL,
    field_sources     TEXT NOT NULL DEFAULT '{}' CHECK (json_type(field_sources) = 'object'),
    fetched_at        TEXT,
    created_at        TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at        TEXT NOT NULL DEFAULT (datetime('now'))
) STRICT;
CREATE INDEX book_isbn13 ON book (isbn13);
CREATE INDEX book_shelf ON book (shelf_id);

CREATE TABLE person (
    id             INTEGER PRIMARY KEY,
    kind           TEXT NOT NULL DEFAULT 'person' CHECK (kind IN ('person', 'organization')),
    name           TEXT NOT NULL CHECK (trim(name) <> ''),
    latin_name     TEXT,
    sort_name      TEXT NOT NULL,
    name_is_manual INTEGER NOT NULL DEFAULT 0 CHECK (name_is_manual IN (0, 1)),
    birth_year     INTEGER,
    death_year     INTEGER,
    created_at     TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at     TEXT NOT NULL DEFAULT (datetime('now'))
) STRICT;

CREATE TABLE person_name (
    id         INTEGER PRIMARY KEY,
    person_id  INTEGER NOT NULL REFERENCES person ON DELETE CASCADE,
    name       TEXT NOT NULL,
    normalized TEXT NOT NULL,
    UNIQUE (person_id, name)
) STRICT;
CREATE INDEX person_name_normalized ON person_name (normalized);

CREATE TABLE person_identifier (
    id        INTEGER PRIMARY KEY,
    person_id INTEGER NOT NULL REFERENCES person ON DELETE CASCADE,
    scheme    TEXT NOT NULL,
    value     TEXT NOT NULL,
    UNIQUE (scheme, value)
) STRICT;
CREATE INDEX person_identifier_person ON person_identifier (person_id);

CREATE TABLE contribution (
    id          INTEGER PRIMARY KEY,
    book_id     INTEGER NOT NULL REFERENCES book ON DELETE CASCADE,
    person_id   INTEGER NOT NULL REFERENCES person ON DELETE RESTRICT,
    role        TEXT NOT NULL CHECK (role IN (
                    'author', 'translator', 'editor', 'illustrator', 'foreword', 'afterword',
                    'other')),
    position    INTEGER NOT NULL,
    credited_as TEXT NOT NULL,
    UNIQUE (book_id, person_id, role)
) STRICT;
CREATE INDEX contribution_person ON contribution (person_id);
