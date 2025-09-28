use axum::{Json, extract::Path, extract::State, http::StatusCode};
use tracing::info;
use uuid::Uuid;

use crate::{
    db::entities::items::{self, Item, ItemChangeset},
    error::Error,
    state::SharedAppState,
};

#[axum::debug_handler]
pub async fn create(
    State(app_state): State<SharedAppState>,
    Json(item): Json<ItemChangeset>,
) -> Result<(StatusCode, Json<Item>), Error> {
    let item = items::create(item, &app_state.db_pool).await?;
    Ok((StatusCode::CREATED, Json(item)))
}

#[axum::debug_handler]
pub async fn read_all(
    State(app_state): State<SharedAppState>,
) -> Result<Json<Vec<items::Item>>, Error> {
    let items = items::load_all(&app_state.db_pool).await?;
    info!("responding with {:?}", items);
    Ok(Json(items))
}

#[axum::debug_handler]
pub async fn read_one(
    State(app_state): State<SharedAppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<items::Item>, Error> {
    let item = items::load(id, &app_state.db_pool).await?;
    Ok(Json(item))
}

#[axum::debug_handler]
pub async fn update(
    State(app_state): State<SharedAppState>,
    Path(id): Path<Uuid>,
    Json(item): Json<items::ItemChangeset>,
) -> Result<Json<items::Item>, Error> {
    let item = items::update(id, item, &app_state.db_pool).await?;
    Ok(Json(item))
}

#[axum::debug_handler]
pub async fn delete(
    State(app_state): State<SharedAppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, Error> {
    items::delete(id, &app_state.db_pool).await?;
    Ok(StatusCode::NO_CONTENT)
}
