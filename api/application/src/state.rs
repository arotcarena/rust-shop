use sqlx::PgPool;

/// État partagé entre tous les handlers.
/// Cloné à chaque requête : très peu coûteux, PgPool est un pointeur partagé.
#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
}
