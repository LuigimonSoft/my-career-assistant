//! Experimental SQLite control adapter. Not rquery-orm or production code.
use rusqlite::{params, Connection, OptionalExtension};
use std::{path::PathBuf, time::Duration};

#[derive(Debug)]
pub enum Error {
    InvalidName,
    InvalidSkill,
    Database(rusqlite::Error),
    Worker(tokio::task::JoinError),
}
impl From<rusqlite::Error> for Error {
    fn from(value: rusqlite::Error) -> Self {
        Self::Database(value)
    }
}
impl From<tokio::task::JoinError> for Error {
    fn from(value: tokio::task::JoinError) -> Self {
        Self::Worker(value)
    }
}

#[derive(Clone)]
pub struct Store {
    path: PathBuf,
}
impl Store {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    fn connect(&self) -> Result<Connection, Error> {
        let conn = Connection::open(&self.path)?;
        conn.busy_timeout(Duration::from_secs(5))?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        Ok(conn)
    }

    async fn run<T: Send + 'static>(
        &self,
        op: impl FnOnce(&mut Connection) -> Result<T, Error> + Send + 'static,
    ) -> Result<T, Error> {
        let store = self.clone();
        tokio::task::spawn_blocking(move || op(&mut store.connect()?)).await?
    }

    pub async fn migrate(&self) -> Result<(), Error> {
        self.run(|conn| {
            let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
            if version == 0 {
                tx.execute_batch(include_str!("../migrations/001_initial.sql"))?;
                tx.pragma_update(None, "user_version", 1)?;
            } else if version != 1 {
                return Err(Error::Database(rusqlite::Error::InvalidQuery));
            }
            tx.commit()?;
            Ok(())
        })
        .await
    }

    pub async fn save_profile(&self, id: String, name: String) -> Result<(), Error> {
        if name.trim().is_empty() {
            return Err(Error::InvalidName);
        }
        self.run(move |conn| {
            conn.execute(
                "INSERT INTO profile(id, name) VALUES (?1, ?2)",
                params![id, name],
            )?;
            Ok(())
        })
        .await
    }

    pub async fn read_profile(&self, id: String) -> Result<Option<String>, Error> {
        self.run(move |conn| {
            Ok(conn
                .query_row("SELECT name FROM profile WHERE id = ?1", [id], |row| {
                    row.get(0)
                })
                .optional()?)
        })
        .await
    }

    pub async fn save_profile_with_skill(
        &self,
        id: String,
        name: String,
        skill: String,
    ) -> Result<(), Error> {
        if name.trim().is_empty() {
            return Err(Error::InvalidName);
        }
        if skill.trim().is_empty() {
            return Err(Error::InvalidSkill);
        }
        self.run(move |conn| {
            let tx = conn.transaction()?;
            tx.execute(
                "INSERT INTO profile(id, name) VALUES (?1, ?2)",
                params![id, name],
            )?;
            tx.execute(
                "INSERT INTO profile_skill(profile_id, skill) VALUES (?1, ?2)",
                params![id, skill],
            )?;
            tx.commit()?;
            Ok(())
        })
        .await
    }

    pub async fn add_skill(&self, id: String, skill: String) -> Result<(), Error> {
        if skill.trim().is_empty() {
            return Err(Error::InvalidSkill);
        }
        self.run(move |conn| {
            conn.execute(
                "INSERT INTO profile_skill(profile_id, skill) VALUES (?1, ?2)",
                params![id, skill],
            )?;
            Ok(())
        })
        .await
    }
}
