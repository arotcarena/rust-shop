use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

/// Erreur commune à tous les handlers : convertie automatiquement en réponse HTTP JSON.
pub enum AppError {
    NotFound,
    Database(sqlx::Error),
}

pub type AppResult<T> = Result<T, AppError>;

// Permet d'utiliser `?` sur les appels sqlx dans les handlers
impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        AppError::Database(error)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "Ressource introuvable"),
            AppError::Database(error) => {
                // Le détail est loggé côté serveur, jamais renvoyé au client
                tracing::error!(%error, "erreur base de données");
                (StatusCode::INTERNAL_SERVER_ERROR, "Erreur interne")
            }
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}
