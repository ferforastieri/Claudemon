use laravel::prelude::*;
use serde_json::{Value, json};

use crate::services::competitive;

#[laravel::query]
pub struct CompetitiveFilters {
    #[default]
    generation: String,
    #[default]
    format: String,
    #[default]
    month: String,
    #[default]
    rating: String,
}

pub async fn index(Query(filters): Query<CompetitiveFilters>) -> laravel::Result<Json<Value>> {
    let data = competitive::index(&filters.generation, &filters.format, &filters.month, &filters.rating).await?;

    Ok(Json(json!({
        "data": data,
        "filters": {
            "generation": filters.generation,
            "format": filters.format,
            "month": filters.month,
            "rating": filters.rating,
        },
    })))
}

pub async fn show(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let data = competitive::detail(id).await?.ok_or_else(|| laravel::abort(404))?;

    Ok(Json(json!({ "data": data })))
}
