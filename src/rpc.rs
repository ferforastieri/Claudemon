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

#[post("/api/rpc")]
pub async fn api_rpc(request: RpcRequest) -> Result<RpcResponse, ServerFnError> {
    #[cfg(feature = "server")]
    {
        Ok(crate::server::dispatch(request).await)
    }
    #[cfg(not(feature = "server"))]
    {
        let _ = request;
        unreachable!("api_rpc runs on the server through the Dioxus fullstack bridge")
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
