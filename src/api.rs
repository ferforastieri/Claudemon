use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::rpc::{RpcRequest, RpcResponse, api_rpc};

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

static AUTH_TOKEN: OnceLock<Mutex<Option<String>>> = OnceLock::new();

fn token_store() -> &'static Mutex<Option<String>> {
    AUTH_TOKEN.get_or_init(|| Mutex::new(load_persisted_token()))
}

fn load_persisted_token() -> Option<String> {
    #[cfg(feature = "web")]
    {
        web_sys::window()
            .and_then(|window| window.local_storage().ok().flatten())
            .and_then(|storage| storage.get_item("claudemon.auth").ok().flatten())
            .filter(|token| !token.is_empty())
    }
    #[cfg(not(feature = "web"))]
    {
        None
    }
}

fn auth_token() -> Option<String> {
    token_store().lock().ok().and_then(|store| store.clone())
}

fn store_token(token: String) {
    if let Ok(mut store) = token_store().lock() {
        *store = Some(token.clone());
    }
    #[cfg(feature = "web")]
    {
        if let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok().flatten()) {
            let _ = storage.set_item("claudemon.auth", &token);
        }
    }
}

fn clear_token() {
    if let Ok(mut store) = token_store().lock() {
        *store = None;
    }
    #[cfg(feature = "web")]
    {
        if let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok().flatten()) {
            let _ = storage.remove_item("claudemon.auth");
        }
    }
}

pub fn set_csrf_token(_token: Option<String>) {}

pub fn base_url() -> &'static str {
    static BASE: OnceLock<String> = OnceLock::new();
    BASE.get_or_init(|| env!("CLAUDEMON_API_URL").trim_end_matches('/').to_string())
}

fn resolve_media(value: Value) -> Value {
    #[cfg(feature = "web")]
    {
        value
    }
    #[cfg(not(feature = "web"))]
    {
        fn walk(value: Value) -> Value {
            match value {
                Value::String(text) if text.starts_with("/media/") => Value::String(format!("{}{}", base_url(), text)),
                Value::Array(items) => Value::Array(items.into_iter().map(walk).collect()),
                Value::Object(map) => Value::Object(map.into_iter().map(|(k, v)| (k, walk(v))).collect()),
                other => other,
            }
        }
        walk(value)
    }
}

fn parse_error(status: u16, body: &Value) -> ApiError {
    let mut message = match status {
        401 => "Sua sessão expirou. Faça login novamente.".to_string(),
        403 => "Você não tem permissão para fazer isso.".to_string(),
        404 => "Não encontramos o recurso solicitado.".to_string(),
        413 => "O conteúdo enviado é grande demais.".to_string(),
        422 => "Revise os campos destacados.".to_string(),
        429 => "Muitas tentativas. Aguarde alguns instantes e tente novamente.".to_string(),
        500 => "Erro interno do servidor. Tente novamente.".to_string(),
        502 | 504 => "O serviço externo está indisponível agora. Tente novamente.".to_string(),
        _ => "Não foi possível concluir a solicitação.".to_string(),
    };
    let mut errors = BTreeMap::new();

    if let Some(detail) = body.get("message").and_then(Value::as_str)
        && !detail.trim().is_empty()
    {
        message = detail.to_string();
    }
    if let Some(map) = body.get("errors").and_then(Value::as_object) {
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

    ApiError {
        status,
        message,
        errors,
    }
}

async fn call(method: &str, path: &str, body: Value) -> ApiResult<Value> {
    let token = auth_token();
    let response = api_rpc(RpcRequest {
        method: method.to_string(),
        path: path.to_string(),
        body,
        token,
    })
    .await
    .map_err(|error| ApiError {
        status: 0,
        message: format!("Falha de comunicação com o servidor: {error}"),
        errors: BTreeMap::new(),
    })?;
    apply_response(response)
}

fn apply_response(response: RpcResponse) -> ApiResult<Value> {
    if let Some(token) = response.token {
        store_token(token);
    }
    if response.clear_token {
        clear_token();
    }
    if !(200..300).contains(&response.status) {
        return Err(parse_error(response.status, &response.body));
    }
    Ok(resolve_media(response.body))
}

fn decode<T: DeserializeOwned>(value: Value) -> ApiResult<T> {
    serde_json::from_value(value).map_err(|error| ApiError {
        status: 200,
        message: format!("Resposta inesperada do servidor: {error}"),
        errors: BTreeMap::new(),
    })
}

pub async fn get<T: DeserializeOwned>(path: &str) -> ApiResult<T> {
    decode(call("GET", path, Value::Null).await?)
}

pub async fn post<T: DeserializeOwned, B: Serialize>(path: &str, body: &B) -> ApiResult<T> {
    let payload = serde_json::to_value(body).map_err(|error| ApiError {
        status: 0,
        message: format!("Falha ao serializar dados: {error}"),
        errors: BTreeMap::new(),
    })?;
    decode(call("POST", path, payload).await?)
}

pub async fn put<T: DeserializeOwned, B: Serialize>(path: &str, body: &B) -> ApiResult<T> {
    let payload = serde_json::to_value(body).map_err(|error| ApiError {
        status: 0,
        message: format!("Falha ao serializar dados: {error}"),
        errors: BTreeMap::new(),
    })?;
    decode(call("PUT", path, payload).await?)
}

pub async fn delete<T: DeserializeOwned>(path: &str) -> ApiResult<T> {
    decode(call("DELETE", path, Value::Null).await?)
}

pub async fn post_empty<T: DeserializeOwned>(path: &str) -> ApiResult<T> {
    decode(call("POST", path, Value::Object(Default::default())).await?)
}

pub async fn session() -> ApiResult<crate::types::SessionData> {
    get("/api/session").await
}

pub async fn refresh_session(state: crate::AppState) -> ApiResult<()> {
    let session = session().await?;
    crate::apply_session(state, session);
    Ok(())
}

pub fn absolute_url(path: &str) -> String {
    let token_suffix = auth_token()
        .map(|token| {
            let separator = if path.contains('?') { "&" } else { "?" };
            format!("{separator}token={}", urlencoding::encode(&token))
        })
        .unwrap_or_default();
    #[cfg(feature = "web")]
    {
        let origin = web_sys::window()
            .and_then(|window| window.location().origin().ok())
            .unwrap_or_default();
        format!("{origin}{path}{token_suffix}")
    }
    #[cfg(not(feature = "web"))]
    {
        format!("{}{}{}", base_url(), path, token_suffix)
    }
}

pub fn public_url(path: &str) -> String {
    #[cfg(feature = "web")]
    {
        let origin = web_sys::window()
            .and_then(|window| window.location().origin().ok())
            .unwrap_or_default();
        format!("{origin}{path}")
    }
    #[cfg(not(feature = "web"))]
    {
        format!("{}{}", base_url(), path)
    }
}

pub fn query_string(params: &[(&str, &str)]) -> String {
    params
        .iter()
        .filter(|(_, value)| !value.trim().is_empty())
        .map(|(key, value)| format!("{}={}", key, urlencoding::encode(value.trim())))
        .collect::<Vec<_>>()
        .join("&")
}
