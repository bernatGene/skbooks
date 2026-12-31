mod columns;
#[cfg(test)]
mod tests;

use std::{
    path::Path,
    sync::{Arc, Mutex},
};

use rusqlite::Connection;
use rusqlite_migration::{M, Migrations};

pub use columns::{Json, Name};

use crate::error::{AppError, AppResult};

const STEPS: &[M] = &[
    M::up(include_str!("001_initial.sql")),
    M::up(include_str!("002_numbered_shelves.sql")),
];
const MIGRATIONS: Migrations = Migrations::from_slice(STEPS);

pub struct Db(Arc<Mutex<Connection>>);

impl Db {
    pub fn open(path: &Path) -> rusqlite_migration::Result<Self> {
        Ok(Self(Arc::new(Mutex::new(prepare(Connection::open(
            path,
        )?)?))))
    }

    /// Runs `work` in a transaction, off the main thread. An error rolls everything back.
    pub async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce(&Connection) -> AppResult<T> + Send + 'static,
    ) -> AppResult<T> {
        let conn = self.0.clone();
        let result = tauri::async_runtime::spawn_blocking(move || {
            let mut conn = conn.lock().unwrap();
            let transaction = conn.transaction()?;
            let value = work(&transaction)?;
            transaction.commit()?;
            Ok(value)
        })
        .await
        .expect("database task panicked");

        result.inspect_err(|error| log::warn!("{error}"))
    }
}

/// Turns an update that matched no row into `NotFound`.
pub fn expect_one(changed_rows: usize) -> AppResult<()> {
    (changed_rows == 1).then_some(()).ok_or(AppError::NotFound)
}

fn prepare(mut conn: Connection) -> rusqlite_migration::Result<Connection> {
    conn.pragma_update(None, "foreign_keys", true)?;
    MIGRATIONS.to_latest(&mut conn)?;
    Ok(conn)
}

#[cfg(test)]
pub fn in_memory() -> Connection {
    prepare(Connection::open_in_memory().unwrap()).unwrap()
}
