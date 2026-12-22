use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ApiError {
    pub status: u16,
    pub message: String,
    pub errors: BTreeMap<String, String>,
}

impl ApiError {
    pub fn field(&self, name: &str) -> Option<String> {
        self.errors.get(name).cloned()
    }

    pub fn is_unauthorized(&self) -> bool {
        self.status == 401
    }

    pub fn is_not_found(&self) -> bool {
        self.status == 404
    }
}

pub type ApiResult<T> = Result<T, ApiError>;

static CSRF_TOKEN: OnceLock<Mutex<Option<String>>> = OnceLock::new();

fn token_store() -> &'static Mutex<Option<String>> {
    CSRF_TOKEN.get_or_init(|| Mutex::new(None))
}

pub fn set_csrf_token(token: Option<String>) {
    if let Ok(mut store) = token_store().lock() {
        if token.is_some() {
            *store = token;
        }
    }
}

fn csrf_token() -> Option<String> {
    let cached = token_store().lock().ok().and_then(|store| store.clone());
    if cached.is_some() {
        return cached;
    }

    #[cfg(feature = "web")]
    {
        let meta = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.query_selector("meta[name='csrf-token']").ok())
            .flatten()
            .and_then(|element| element.get_attribute("content"));
        if meta.is_some() {
            return meta;
        }
    }

    None
}

#[cfg(feature = "web")]
mod transport {
    use super::*;
    use gloo_net::http::{Request, RequestBuilder};

    fn base_url() -> &'static str {
        ""
    }

    fn prepare(builder: RequestBuilder, method: &str) -> ApiResult<RequestBuilder> {
        let mut builder = builder
            .credentials(web_sys::RequestCredentials::SameOrigin)
            .header("Accept", "application/json");
        if method != "GET" {
            if let Some(token) = csrf_token() {
                builder = builder.header("X-CSRF-TOKEN", &token);
            }
        }
        Ok(builder)
    }

    pub async fn get_text(path: &str) -> ApiResult<(u16, String)> {
        get_impl(path).await
    }

    async fn get_impl(path: &str) -> ApiResult<(u16, String)> {
        let url = format!("{}{}", base_url(), path);
        let request = prepare(Request::get(&url), "GET")?.build().map_err(|error| ApiError {
            status: 0,
            message: format!("Falha de rede: {error}"),
            errors: BTreeMap::new(),
        })?;
        let response = request.send().await.map_err(|error| ApiError {
            status: 0,
            message: format!("Falha de rede: {error}"),
            errors: BTreeMap::new(),
        })?;
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        Ok((status, body))
    }

    pub async fn request_json(method: &str, path: &str, body: Option<String>) -> ApiResult<(u16, String)> {
        let url = format!("{}{}", base_url(), path);
        let builder = match method {
            "POST" => Request::post(&url),
            "PUT" => Request::put(&url),
            "DELETE" => Request::delete(&url),
            _ => Request::get(&url),
        };
        let builder = prepare(builder, method)?;
        let request = match body {
            Some(body) => builder
                .header("Content-Type", "application/json")
                .body(body)
                .map_err(|error| ApiError {
                    status: 0,
                    message: format!("Falha ao preparar requisição: {error}"),
                    errors: BTreeMap::new(),
                })?,
            None => builder.build().map_err(|error| ApiError {
                status: 0,
                message: format!("Falha ao preparar requisição: {error}"),
                errors: BTreeMap::new(),
            })?,
        };
        let response = request.send().await.map_err(|error| ApiError {
            status: 0,
            message: format!("Falha de rede: {error}"),
            errors: BTreeMap::new(),
        })?;
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        Ok((status, text))
    }
}

#[cfg(not(feature = "web"))]
mod transport {
    use std::sync::OnceLock;

    use reqwest::Client;

    use super::*;

    pub fn base_url() -> &'static str {
        static BASE: OnceLock<String> = OnceLock::new();
        BASE.get_or_init(|| {
            let configured = env!("CLAUDEMON_API_URL");
            configured.trim_end_matches('/').to_string()
        })
    }

    fn client() -> &'static Client {
        static CLIENT: OnceLock<Client> = OnceLock::new();
        CLIENT.get_or_init(|| {
            Client::builder()
                .cookie_store(true)
                .build()
                .unwrap_or_else(|_| Client::new())
        })
    }

    pub async fn get_text(path: &str) -> ApiResult<(u16, String)> {
        let url = format!("{}{}", base_url(), path);
        let mut request = client().get(url).header("Accept", "application/json");
        if let Some(token) = csrf_token() {
            request = request.header("X-CSRF-TOKEN", token);
        }
        let response = request.send().await.map_err(|error| ApiError {
            status: 0,
            message: format!("Falha de rede: {error}"),
            errors: BTreeMap::new(),
        })?;
        let status = response.status().as_u16();
        let body = response.text().await.unwrap_or_default();
        Ok((status, body))
    }

    pub async fn request_json(method: &str, path: &str, body: Option<String>) -> ApiResult<(u16, String)> {
        let url = format!("{}{}", base_url(), path);
        let mut request = match method {
            "POST" => client().post(url),
            "PUT" => client().put(url),
            "DELETE" => client().delete(url),
            _ => client().get(url),
        }
        .header("Accept", "application/json");
        if let Some(token) = csrf_token() {
            request = request.header("X-CSRF-TOKEN", token);
        }
        if let Some(body) = body {
            request = request.header("Content-Type", "application/json").body(body);
        }
        let response = request.send().await.map_err(|error| ApiError {
            status: 0,
            message: format!("Falha de rede: {error}"),
            errors: BTreeMap::new(),
        })?;
        let status = response.status().as_u16();
        let text = response.text().await.unwrap_or_default();
        Ok((status, text))
    }
}

fn parse_error(status: u16, body: &str) -> ApiError {
    let mut message = match status {
        401 => "Sua sessão expirou. Faça login novamente.".to_string(),
        403 => "Você não tem permissão para fazer isso.".to_string(),
        404 => "Não encontramos o recurso solicitado.".to_string(),
        413 => "O conteúdo enviado é grande demais.".to_string(),
        419 => "Sua sessão expirou. Recarregue a página e tente novamente.".to_string(),
        429 => "Muitas tentativas. Aguarde alguns instantes e tente novamente.".to_string(),
        500 => "Erro interno do servidor. Tente novamente.".to_string(),
        502 | 504 => "O serviço externo está indisponível agora. Tente novamente.".to_string(),
        _ => "Não foi possível concluir a solicitação.".to_string(),
    };
    let mut errors = BTreeMap::new();

    if let Ok(value) = serde_json::from_str::<Value>(body) {
        if let Some(detail) = value.get("message").and_then(Value::as_str) {
            if !detail.trim().is_empty() {
                message = detail.to_string();
            }
        }
        if let Some(map) = value.get("errors").and_then(Value::as_object) {
            for (field, messages) in map {
                let first = match messages {
                    Value::Array(items) => items.iter().find_map(Value::as_str).map(str::to_string),
                    Value::String(text) => Some(text.clone()),
                    _ => None,
                };
                if let Some(first) = first {
                    errors.insert(field.clone(), first);
                }
            }
        }
    }

    ApiError {
        status,
        message,
        errors,
    }
}

fn decode<T: DeserializeOwned>(status: u16, body: String) -> ApiResult<T> {
    if !(200..300).contains(&status) {
        return Err(parse_error(status, &body));
    }
    serde_json::from_str::<T>(&body).map_err(|error| ApiError {
        status,
        message: format!("Resposta inesperada do servidor: {error}"),
        errors: BTreeMap::new(),
    })
}

pub async fn get<T: DeserializeOwned>(path: &str) -> ApiResult<T> {
    let (status, body) = transport::get_text(path).await?;
    decode(status, body)
}

pub async fn post<T: DeserializeOwned, B: Serialize>(path: &str, body: &B) -> ApiResult<T> {
    let payload = serde_json::to_string(body).map_err(|error| ApiError {
        status: 0,
        message: format!("Falha ao serializar dados: {error}"),
        errors: BTreeMap::new(),
    })?;
    let (status, body) = transport::request_json("POST", path, Some(payload)).await?;
    decode(status, body)
}

pub async fn put<T: DeserializeOwned, B: Serialize>(path: &str, body: &B) -> ApiResult<T> {
    let payload = serde_json::to_string(body).map_err(|error| ApiError {
        status: 0,
        message: format!("Falha ao serializar dados: {error}"),
        errors: BTreeMap::new(),
    })?;
    let (status, body) = transport::request_json("PUT", path, Some(payload)).await?;
    decode(status, body)
}

pub async fn delete<T: DeserializeOwned>(path: &str) -> ApiResult<T> {
    let (status, body) = transport::request_json("DELETE", path, None).await?;
    decode(status, body)
}

pub async fn post_empty<T: DeserializeOwned>(path: &str) -> ApiResult<T> {
    let (status, body) = transport::request_json("POST", path, Some("{}".to_string())).await?;
    decode(status, body)
}

pub async fn session() -> ApiResult<crate::types::SessionData> {
    get("/api/session").await
}

pub async fn refresh_session(state: crate::AppState) -> ApiResult<()> {
    let session = session().await?;
    crate::apply_session(state, session);
    Ok(())
}

#[cfg(feature = "web")]
pub fn absolute_url(path: &str) -> String {
    let origin = web_sys::window()
        .and_then(|window| window.location().origin().ok())
        .unwrap_or_default();
    format!("{origin}{path}")
}

#[cfg(not(feature = "web"))]
pub fn absolute_url(path: &str) -> String {
    format!("{}{}", transport::base_url(), path)
}

pub fn query_string(params: &[(&str, &str)]) -> String {
    params
        .iter()
        .filter(|(_, value)| !value.trim().is_empty())
        .map(|(key, value)| format!("{}={}", key, urlencoding::encode(value.trim())))
        .collect::<Vec<_>>()
        .join("&")
}
