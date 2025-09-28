use crate::config::Config;
use crate::db::{DbPool, connect_pool};
use std::sync::Arc;

pub type SharedAppState = Arc<AppState>;

#[derive(Clone)]
pub struct AppState {
    pub db_pool: DbPool,
}

pub async fn init_app_state(config: Config) -> AppState {
    let db_pool = connect_pool(config.database)
        .await
        .expect("Could not connect to database!");

    AppState { db_pool }
}
