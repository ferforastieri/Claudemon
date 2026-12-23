#[cfg(feature = "server")]
use dioxus::fullstack::HeaderMap;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RpcRequest {
    pub method: String,
    pub path: String,
    #[serde(default)]
    pub body: Value,
    #[serde(default)]
    pub token: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RpcResponse {
    pub status: u16,
    pub body: Value,
    #[serde(default)]
    pub token: Option<String>,
    #[serde(default)]
    pub clear_token: bool,
}

#[post("/api/rpc", headers: HeaderMap)]
pub async fn api_rpc(request: RpcRequest) -> Result<RpcResponse, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let client_key = client_key_from_headers(&headers);
        Ok(crate::server::dispatch(request, &client_key).await)
    }
    #[cfg(not(feature = "server"))]
    {
        let _ = request;
        unreachable!("api_rpc runs on the server through the Dioxus fullstack bridge")
    }
}

#[cfg(feature = "server")]
fn client_key_from_headers(headers: &HeaderMap) -> String {
    let header = |name: &str| {
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(',').next())
            .map(str::trim)
            .filter(|value| !value.is_empty())
    };
    header("cf-connecting-ip")
        .or_else(|| header("x-forwarded-for"))
        .or_else(|| header("x-real-ip"))
        .unwrap_or("unknown")
        .chars()
        .take(64)
        .collect()
}

#[cfg(all(test, feature = "server"))]
mod tests {
    use super::*;
    use dioxus::fullstack::HeaderValue;

    #[test]
    fn client_key_prefers_edge_headers_and_takes_first_proxy_ip() {
        let mut headers = HeaderMap::new();
        assert_eq!(client_key_from_headers(&headers), "unknown");
        headers.insert("x-forwarded-for", HeaderValue::from_static("203.0.113.5, 10.0.0.1"));
        assert_eq!(client_key_from_headers(&headers), "203.0.113.5");
        headers.insert("cf-connecting-ip", HeaderValue::from_static("198.51.100.7"));
        assert_eq!(client_key_from_headers(&headers), "198.51.100.7");
        headers.insert("x-real-ip", HeaderValue::from_static("192.0.2.10"));
        assert_eq!(client_key_from_headers(&headers), "198.51.100.7");
    }
}

#[get("/api/account/export?token")]
pub async fn account_export(token: Option<String>) -> Result<String, ServerFnError> {
    #[cfg(feature = "server")]
    {
        Ok(crate::server::account_export(token).await)
    }
    #[cfg(not(feature = "server"))]
    {
        let _ = token;
        unreachable!("account_export runs on the server through the Dioxus fullstack bridge")
    }
}
