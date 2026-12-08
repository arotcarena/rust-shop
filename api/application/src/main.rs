mod error;
mod pagination;
mod state;
mod users;

use axum::{Router, extract::State, http::StatusCode, routing::get};
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

use crate::state::AppState;

#[tokio::main]
async fn main() {
    // Logs : niveau piloté par RUST_LOG (dans .env), "info" par défaut
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL manquante");

    // Pool de connexions créé une seule fois au démarrage, partagé par tous les handlers
    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .expect("Connexion à PostgreSQL impossible");

    // Applique les migrations de ./migrations qui ne l'ont pas encore été
    // (elles sont embarquées dans le binaire à la compilation)
    sqlx::migrate!()
        .run(&db)
        .await
        .expect("Échec des migrations");

    let app = Router::new()
        .route("/health", get(health))
        .merge(users::router())
        .with_state(AppState { db });

    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .expect("Impossible d'écouter sur le port");

    tracing::info!("API en écoute sur le port {port}");
    axum::serve(listener, app).await.expect("Erreur du serveur");
}

/// Vérifie que l'API répond ET que la base est joignable
async fn health(State(state): State<AppState>) -> Result<&'static str, StatusCode> {
    sqlx::query("SELECT 1")
        .execute(&state.db)
        .await
        .map(|_| "ok")
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)
}
