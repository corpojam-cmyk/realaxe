use anyhow::Result;
use surrealdb::Surreal;
use surrealdb::engine::remote::ws::{Client, Ws};
use surrealdb::opt::auth::Root;
use thiserror::Error;
use tracing::info;

use crate::config::DatabaseConfig;
pub type DbPool = Surreal<Client>;

pub mod entities;

#[derive(Error, Debug)]
pub enum Error {
    #[error("db err")]
    DbError(#[from] surrealdb::Error),
    #[error("no record found")]
    NoRecordFound,
    #[error("validation failed")]
    ValidationError(#[from] validator::ValidationErrors),
}

pub async fn connect_pool(config: DatabaseConfig) -> Result<DbPool, anyhow::Error> {
    let db_user = Root {
        username: &config.username,
        password: &config.password,
    };
    info!("config :\n {:?}", config);
    let pool = Surreal::new::<Ws>(config.url).await?;
    pool.signin(db_user).await?;
    pool.use_ns(config.namespace).use_db(config.db).await?;
    Ok(pool)
}

/*
pub async fn insert<T: Serialize>(&self, table: &str, record: T) -> Result<Record> {
    let created: Vec<Record> = self.db.create(table).content(record).await?;
    created
        .into_iter()
        .next()
        .ok_or(Error::OtherError(format!("Failed to insert data.")))
}

pub async fn select<T: DeserializeOwned>(&self, table: &str) -> Result<Vec<T>> {
    let result: Vec<T> = self.db.select(table).await?;
    Ok(result)
}

pub async fn delete(&self, table: &str, id: &str) -> Result<Option<Record>> {
    let result: Option<Record> = self.db.delete((table, id)).await?;
    Ok(result)
}

 */
