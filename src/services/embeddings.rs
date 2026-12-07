use std::sync::Arc;

use laravel::http::client::{self, Error};

use crate::config::services::Ai;

pub const DIMENSIONS: usize = 768;

pub async fn embed(texts: &[String]) -> laravel::Result<Vec<Vec<f32>>> {
    if texts.is_empty() {
        return Ok(Vec::new());
    }

    let app_config = laravel::config();
    let config = Arc::new(app_config.section::<Ai>());
    let account = config.account_id.as_deref().unwrap_or("test");

    let (url, payload) = match config.gateway_id.as_deref().filter(|gateway| !gateway.is_empty()) {
        Some(gateway) => (
            format!("https://gateway.ai.cloudflare.com/v1/{account}/{gateway}/workers-ai/v1/embeddings"),
            serde_json::json!({
                "model": config.embedding_model,
                "input": texts,
            }),
        ),
        None => (
            format!(
                "https://api.cloudflare.com/client/v4/accounts/{account}/ai/run/{}",
                config.embedding_model
            ),
            serde_json::json!({ "text": texts }),
        ),
    };

    let mut request = client::post(&url).timeout(config.timeout).json(payload);

    if let Some(token) = config.api_token.as_deref() {
        request = request.token(token);
    }

    let response = match request.ensure_successful().await {
        Ok(response) => response,
        Err(Error::Status(response)) => {
            return Err(laravel::abort_with(
                502,
                format!("Embeddings retornaram o status {}.", response.status()),
            ));
        }
        Err(_) => {
            return Err(laravel::abort_with(
                504,
                "O serviço de embeddings demorou demais ou ficou indisponível.",
            ));
        }
    };
    let body: serde_json::Value = response.json()?;
    let data = body
        .get("data")
        .or_else(|| body.pointer("/result/data"))
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| laravel::abort_with(502, "Resposta de embeddings inválida."))?;

    let vectors = data
        .iter()
        .map(|entry| -> laravel::Result<Vec<f32>> {
            let embedding = entry
                .as_array()
                .or_else(|| entry.get("embedding").and_then(serde_json::Value::as_array))
                .ok_or_else(|| laravel::abort_with(502, "Embedding ausente na resposta."))?
                .iter()
                .map(|value| value.as_f64().unwrap_or(0.0) as f32)
                .collect::<Vec<_>>();

            Ok(embedding)
        })
        .collect::<laravel::Result<Vec<_>>>()?;

    if vectors.len() != texts.len() || vectors.iter().any(|vector| vector.len() != DIMENSIONS) {
        return Err(laravel::abort_with(
            502,
            "A resposta de embeddings não tem as dimensões esperadas.",
        ));
    }

    Ok(vectors)
}
