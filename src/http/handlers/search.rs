use laravel::prelude::*;
use serde_json::{Value, json};

use crate::services::search;

#[laravel::query]
pub struct SearchFilters {
    #[default]
    q: String,
}

pub async fn index(Query(filters): Query<SearchFilters>) -> laravel::Result<Json<Value>> {
    let query = filters.q.trim();
    let results = search::search(query).await?;

    Ok(Json(json!({
        "query": query,
        "results": results,
    })))
}
