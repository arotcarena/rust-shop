use serde::{Deserialize, Serialize};
use uuid::Uuid;

const DEFAULT_LIMIT: i64 = 50;
const MAX_LIMIT: i64 = 100;

/// Paramètres de pagination par curseur : `?limit=20&after=<id>`
#[derive(Deserialize)]
pub struct CursorParams {
    /// Id du dernier élément de la page précédente
    pub after: Option<Uuid>,
    pub limit: Option<i64>,
}

impl CursorParams {
    /// Limite demandée, bornée entre 1 et MAX_LIMIT
    pub fn limit(&self) -> i64 {
        self.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT)
    }
}

/// Une page de résultats + le curseur pour obtenir la suivante
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page<T> {
    pub items: Vec<T>,
    /// À passer en `after` pour la page suivante ; null s'il n'y en a plus
    pub next_cursor: Option<Uuid>,
}

impl<T> Page<T> {
    /// `rows` doit avoir été chargé avec `limit + 1` lignes :
    /// la ligne en trop indique qu'il existe une page suivante.
    pub fn from_rows(mut rows: Vec<T>, limit: i64, id_of: impl Fn(&T) -> Uuid) -> Self {
        let has_more = rows.len() as i64 > limit;
        if has_more {
            rows.truncate(limit as usize);
        }
        let next_cursor = if has_more { rows.last().map(id_of) } else { None };
        Page { items: rows, next_cursor }
    }
}
