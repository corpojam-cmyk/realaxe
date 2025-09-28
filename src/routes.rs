use axum::{
    Router,
    //    middleware::from_fn_with_state,
    routing::{delete, get, patch, post},
};

use std::sync::Arc;

//  use crate::middlewares::auth::auth;
use crate::state::AppState;

pub fn init_routes(app_state: AppState) -> Router {
    let shared_app_state = Arc::new(app_state);
    Router::new()
        .route("/", get(|| async { "=:-]" }))
        .route("/create", post(crate::controllers::items::create))
        .route("/read_all", get(crate::controllers::items::read_all))
        .route("/read_one/{i}", get(crate::controllers::items::read_one))
        .route("/update/{i}", patch(crate::controllers::items::update))
        .route("/delete/{i}", delete(crate::controllers::items::delete))
        //.route_layer(from_fn_with_state(app_state.clone(), auth))
        .with_state(shared_app_state)
}
