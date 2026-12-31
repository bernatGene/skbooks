# Search test

Throwaway comparison of fzf-style matching (`nucleo`, `frizbee`) and word matching with edit distance (`rapidfuzz`).

    cargo run --release                          # all measurements, takes about 4 minutes
    cargo run --release -- "rodoreda plaça" ...  # try your own searches

`books.json` has 103 sample books, about 12,000 real titles from Open Library, and made-up title/author combinations up to 20,000.
