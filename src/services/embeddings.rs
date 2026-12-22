use serde_json::{Value, json};

use crate::config::AiConfig;
use crate::error::{AppError, AppResult};

pub const DIMENSIONS: usize = 768;

pub async fn embed(texts: &[String]) -> AppResult<Vec<Vec<f32>>> {
    if texts.is_empty() {
        return Ok(Vec::new());
    }
    let config = AiConfig::from_env();
    let account = config.account();
    let (url, payload) = match config.gateway_id.as_deref() {
        Some(gateway) => (
            format!(
                "{}/{account}/{gateway}/workers-ai/v1/embeddings",
                crate::config::ai_gateway_base()
            ),
            json!({
                "model": config.embedding_model,
                "input": texts,
            }),
        ),
        None => (
            format!(
                "{}/accounts/{account}/ai/run/{}",
                crate::config::ai_api_base(),
                config.embedding_model
            ),
            json!({ "text": texts }),
        ),
    };

    let client = crate::config::http_client(config.timeout);
    let mut request = client.post(&url).json(&payload);
    if let Some(token) = config.api_token.as_deref() {
        request = request.bearer_auth(token);
    }
    let response = match request.send().await {
        Ok(response) => response,
        Err(_) => {
            return Err(AppError::new(
                504,
                "O serviço de embeddings demorou demais ou ficou indisponível.",
            ));
        }
    };
    if !response.status().is_success() {
        return Err(AppError::new(
            502,
            format!("Embeddings retornaram o status {}.", response.status()),
        ));
    }
    let body: Value = response
        .json()
        .await
        .map_err(|_| AppError::new(502, "Resposta de embeddings inválida."))?;
    let data = body
        .get("data")
        .or_else(|| body.pointer("/result/data"))
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::new(502, "Resposta de embeddings inválida."))?;

    let vectors = data
        .iter()
        .map(|entry| -> AppResult<Vec<f32>> {
            let embedding = entry
                .as_array()
                .or_else(|| entry.get("embedding").and_then(Value::as_array))
                .ok_or_else(|| AppError::new(502, "Embedding ausente na resposta."))?
                .iter()
                .map(|value| value.as_f64().unwrap_or(0.0) as f32)
                .collect::<Vec<_>>();
            Ok(embedding)
        })
        .collect::<AppResult<Vec<_>>>()?;

    if vectors.len() != texts.len() || vectors.iter().any(|vector| vector.len() != DIMENSIONS) {
        return Err(AppError::new(
            502,
            "A resposta de embeddings não tem as dimensões esperadas.",
        ));
    }
    Ok(vectors)
}
