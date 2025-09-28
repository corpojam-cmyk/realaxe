use axum::{
    body::Body,
    extract::State,
    http::{self, Request, StatusCode},
    middleware::Next,
    response::Response,
};

use crate::db::entities::api_users;
use crate::state::SharedAppState;

#[tracing::instrument(skip_all, fields(rejection_reason = tracing::field::Empty))]
pub async fn auth(
    State(app_state): State<SharedAppState>,
    mut req: Request<Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    //todo!("Implement this (return `next.run(req).await` to continue processing the request or Err(StatusCode) to error out).")
    let auth_header = req
        .headers()
        .get(http::header::AUTHORIZATION)
        .and_then(|header| header.to_str().ok());

    let auth_header = if let Some(auth_header) = auth_header {
        auth_header
    } else {
        return Err(StatusCode::UNAUTHORIZED);
    };

    match api_users::load_with_token(auth_header, &app_state.db_pool).await {
        Ok(Some(current_user)) => {
            req.extensions_mut().insert(current_user);
            Ok(next.run(req).await)
        }
        Ok(None) => {
            return Err(StatusCode::UNAUTHORIZED);
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
