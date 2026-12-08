//! Module users : modèle, accès base (repository) et handlers HTTP.

mod handlers;
mod model;
mod repository;

use axum::{Router, routing::get};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/users", get(handlers::list))
        .route("/users/{id}", get(handlers::get))
}
