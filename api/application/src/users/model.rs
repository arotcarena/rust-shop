use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

/// Utilisateur tel qu'exposé par l'API.
/// Volontairement SANS password_hash : ce champ ne doit jamais sortir de la base.
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
