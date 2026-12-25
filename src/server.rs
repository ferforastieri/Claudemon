use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::db::{db, format_optional_timestamp, format_timestamp, now_db};
use crate::error::{AppError, AppResult};
use crate::rpc::{RpcRequest, RpcResponse};
use crate::services::{
    ai_chat, cards, cards_sync, competitive, competitive_sync, damage, grading, news, news_ingest, pokedex,
    pokemon_sync, rag, search, tcgdex, teams,
};
use crate::sqlx::{PgPool, Row};
use crate::types::*;
use chrono::NaiveDateTime;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Clone)]
struct AccountRow {
    id: i64,
    name: String,
    email: String,
    password: String,
    email_verified_at: Option<NaiveDateTime>,
    is_admin: bool,
    created_at: Option<NaiveDateTime>,
    updated_at: Option<NaiveDateTime>,
}

impl AccountRow {
    fn public(&self) -> User {
        User {
            id: self.id as u64,
            name: self.name.clone(),
            email: self.email.clone(),
            email_verified_at: format_optional_timestamp(self.email_verified_at),
            is_admin: self.is_admin,
            created_at: format_optional_timestamp(self.created_at),
            updated_at: format_optional_timestamp(self.updated_at),
        }
    }
}

fn account_from_row(row: &crate::sqlx::postgres::PgRow) -> AccountRow {
    AccountRow {
        id: row.get("id"),
        name: row.get("name"),
        email: row.get("email"),
        password: row.get("password"),
        email_verified_at: row.get("email_verified_at"),
        is_admin: row.get("is_admin"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

const USER_COLUMNS: &str =
    "u.id, u.name, u.email, u.password, u.email_verified_at, u.is_admin, u.created_at, u.updated_at";

fn ok(body: Value) -> RpcResponse {
    RpcResponse {
        status: 200,
        body,
        token: None,
        clear_token: false,
    }
}

fn ok_with_token(body: Value, token: String) -> RpcResponse {
    RpcResponse {
        status: 200,
        body,
        token: Some(token),
        clear_token: false,
    }
}

fn error_response(error: AppError) -> RpcResponse {
    RpcResponse {
        status: error.status,
        body: error.body(),
        token: None,
        clear_token: false,
    }
}

fn validation(errors: BTreeMap<String, Vec<String>>) -> AppError {
    AppError::validation(errors, "Revise os campos destacados.")
}

fn add_error(errors: &mut BTreeMap<String, Vec<String>>, field: &str, message: &str) {
    errors.entry(field.to_string()).or_default().push(message.to_string());
}

fn is_email(value: &str) -> bool {
    let value = value.trim();
    if value.is_empty() || value.chars().any(char::is_whitespace) {
        return false;
    }
    let mut parts = value.split('@');
    let Some(local) = parts.next() else {
        return false;
    };
    let Some(domain) = parts.next() else {
        return false;
    };
    if parts.next().is_some() || local.is_empty() || domain.is_empty() {
        return false;
    }
    domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
}

fn is_http_url(value: &str) -> bool {
    url::Url::parse(value.trim())
        .map(|url| matches!(url.scheme(), "http" | "https") && url.host_str().is_some())
        .unwrap_or(false)
}

fn decode_segment(value: &str) -> String {
    urlencoding::decode(value)
        .map(|value| value.into_owned())
        .unwrap_or_else(|_| value.to_string())
}

fn parse_path(raw: &str) -> (String, BTreeMap<String, String>) {
    let (path, query) = raw.split_once('?').unwrap_or((raw, ""));
    let mut params = BTreeMap::new();
    for pair in query.split('&').filter(|part| !part.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        let key = urlencoding::decode(key)
            .map(|value| value.into_owned())
            .unwrap_or_else(|_| key.to_string());
        let value = urlencoding::decode(value)
            .map(|value| value.into_owned())
            .unwrap_or_else(|_| value.to_string());
        params.insert(key, value);
    }
    (path.to_string(), params)
}

fn parse_page(params: &BTreeMap<String, String>) -> u32 {
    params
        .get("page")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(1)
        .max(1)
}

fn hash_password(password: &str) -> AppResult<String> {
    let rounds = crate::config::bcrypt_rounds();
    let parts = bcrypt::hash_with_result(password, rounds).map_err(AppError::internal)?;
    Ok(parts.format_for_version(bcrypt::Version::TwoY))
}

fn verify_password(password: &str, hash: &str) -> bool {
    bcrypt::verify(password, hash).unwrap_or(false)
}

async fn create_session(pool: &PgPool, user_id: i64) -> AppResult<String> {
    let token = crate::db::random_token();
    let now = now_db();
    crate::sqlx::query(
        "INSERT INTO sessions (id, user_id, ip_address, user_agent, payload, last_activity)
         VALUES ($1, $2, NULL, NULL, $3, $4)",
    )
    .bind(&token)
    .bind(user_id)
    .bind(json!({ "token": token }).to_string())
    .bind(now)
    .execute(pool)
    .await?;
    Ok(token)
}

async fn user_for_token(pool: &PgPool, token: Option<&str>) -> AppResult<Option<AccountRow>> {
    let Some(token) = token.map(str::trim).filter(|token| !token.is_empty()) else {
        return Ok(None);
    };
    let sql = format!("SELECT {USER_COLUMNS} FROM users u INNER JOIN sessions s ON s.user_id = u.id WHERE s.id = $1");
    let row = crate::sqlx::query(&sql).bind(token).fetch_optional(pool).await?;
    if row.is_some() {
        let _ = crate::sqlx::query("UPDATE sessions SET last_activity = $1 WHERE id = $2")
            .bind(now_db())
            .bind(token)
            .execute(pool)
            .await;
    }
    Ok(row.as_ref().map(account_from_row))
}

async fn current_user(pool: &PgPool, request: &RpcRequest) -> AppResult<Option<AccountRow>> {
    user_for_token(pool, request.token.as_deref()).await
}

async fn require_user(pool: &PgPool, request: &RpcRequest) -> AppResult<AccountRow> {
    current_user(pool, request).await?.ok_or_else(AppError::unauthorized)
}

async fn require_admin(pool: &PgPool, request: &RpcRequest) -> AppResult<AccountRow> {
    let user = require_user(pool, request).await?;
    if !user.is_admin {
        return Err(AppError::new(403, "Acesso restrito a administradores."));
    }
    Ok(user)
}

#[derive(Default)]
struct RateState {
    hits: HashMap<String, Vec<Instant>>,
}

fn rate_state() -> &'static Mutex<RateState> {
    static STATE: OnceLock<Mutex<RateState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(RateState::default()))
}

fn rate_guard(key: &str, limit: usize, seconds: u64) -> AppResult<()> {
    let mut state = rate_state().lock().map_err(|_| AppError::internal("rate lock"))?;
    let now = Instant::now();
    let window = Duration::from_secs(seconds);
    let entry = state.hits.entry(key.to_string()).or_default();
    entry.retain(|time| now.duration_since(*time) < window);
    if entry.len() >= limit {
        return Err(AppError::new(
            429,
            "Muitas tentativas. Aguarde alguns instantes e tente novamente.",
        ));
    }
    entry.push(now);
    Ok(())
}

fn rate_exceeded(key: &str, limit: usize, seconds: u64) -> bool {
    let Ok(mut state) = rate_state().lock() else {
        return false;
    };
    let now = Instant::now();
    let window = Duration::from_secs(seconds);
    let entry = state.hits.entry(key.to_string()).or_default();
    entry.retain(|time| now.duration_since(*time) < window);
    entry.len() >= limit
}

fn rate_record(key: &str) {
    if let Ok(mut state) = rate_state().lock() {
        state.hits.entry(key.to_string()).or_default().push(Instant::now());
    }
}

fn rate_clear(key: &str) {
    if let Ok(mut state) = rate_state().lock() {
        state.hits.remove(key);
    }
}

async fn handle_register(pool: &PgPool, request: &RpcRequest) -> AppResult<RpcResponse> {
    rate_guard("register", 5, 60)?;
    let body = &request.body;
    let name = body
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let email = body
        .get("email")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_lowercase();
    let password = body.get("password").and_then(Value::as_str).unwrap_or("");
    let confirmation = body
        .get("password_confirmation")
        .or_else(|| body.get("passwordConfirmation"))
        .and_then(Value::as_str)
        .unwrap_or("");

    let mut errors = BTreeMap::new();
    if name.is_empty() {
        add_error(&mut errors, "name", "Informe seu nome.");
    } else if name.chars().count() > 255 {
        add_error(&mut errors, "name", "O nome pode ter no máximo 255 caracteres.");
    }
    if email.is_empty() {
        add_error(&mut errors, "email", "Informe seu e-mail.");
    } else if !is_email(&email) {
        add_error(&mut errors, "email", "Informe um e-mail válido.");
    }
    if password.is_empty() {
        add_error(&mut errors, "password", "Informe uma senha.");
    } else if password.len() < 8 {
        add_error(&mut errors, "password", "A senha precisa ter pelo menos 8 caracteres.");
    }
    if password != confirmation {
        add_error(&mut errors, "password", "As senhas não coincidem.");
        add_error(&mut errors, "password_confirmation", "As senhas não coincidem.");
    }
    if !errors.is_empty() {
        return Err(validation(errors));
    }
    let duplicate: i64 = crate::sqlx::query_scalar("SELECT count(*) FROM users WHERE lower(email) = $1")
        .bind(&email)
        .fetch_one(pool)
        .await?;
    if duplicate > 0 {
        let mut errors = BTreeMap::new();
        add_error(&mut errors, "email", "Este e-mail já está em uso.");
        return Err(validation(errors));
    }
    let hash = hash_password(password)?;
    let now = now_db();
    let id: i64 = crate::sqlx::query_scalar(
        "INSERT INTO users (name, email, email_verified_at, password, remember_token, created_at, updated_at, is_admin)
         VALUES ($1, $2, $4, $3, NULL, $4, $4, false) RETURNING id",
    )
    .bind(&name)
    .bind(&email)
    .bind(&hash)
    .bind(now)
    .fetch_one(pool)
    .await?;
    let token = create_session(pool, id).await?;
    Ok(ok_with_token(
        json!({
            "status": "Conta criada.",
            "redirect": "/perfil",
        }),
        token,
    ))
}

async fn handle_login(pool: &PgPool, request: &RpcRequest) -> AppResult<RpcResponse> {
    let email = request
        .body
        .get("email")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_lowercase();
    let password = request.body.get("password").and_then(Value::as_str).unwrap_or("");
    let mut errors = BTreeMap::new();
    if email.is_empty() {
        add_error(&mut errors, "email", "Informe seu e-mail.");
    } else if !is_email(&email) {
        add_error(&mut errors, "email", "Informe um e-mail válido.");
    }
    if password.is_empty() {
        add_error(&mut errors, "password", "Informe sua senha.");
    }
    if !errors.is_empty() {
        return Err(validation(errors));
    }
    let key = format!("login:{email}");
    if rate_exceeded(&key, 5, 60) {
        return Err(AppError::new(
            429,
            "Muitas tentativas. Aguarde alguns instantes e tente novamente.",
        ));
    }
    let sql = format!("SELECT {USER_COLUMNS} FROM users u WHERE lower(u.email) = $1");
    let row = crate::sqlx::query(&sql).bind(&email).fetch_optional(pool).await?;
    let user = match row {
        Some(row) if verify_password(password, &row.get::<String, _>("password")) => account_from_row(&row),
        _ => {
            rate_record(&key);
            let mut errors = BTreeMap::new();
            add_error(&mut errors, "email", "E-mail ou senha incorretos.");
            return Err(validation(errors));
        }
    };
    rate_clear(&key);
    let token = create_session(pool, user.id).await?;
    Ok(ok_with_token(json!({ "redirect": "/perfil" }), token))
}

async fn handle_logout(pool: &PgPool, request: &RpcRequest) -> AppResult<RpcResponse> {
    if let Some(token) = request
        .token
        .as_deref()
        .map(str::trim)
        .filter(|token| !token.is_empty())
    {
        crate::sqlx::query("DELETE FROM sessions WHERE id = $1")
            .bind(token)
            .execute(pool)
            .await?;
    }
    let mut response = ok(json!({ "redirect": "/" }));
    response.clear_token = true;
    Ok(response)
}

async fn handle_profile_get(user: AccountRow) -> AppResult<RpcResponse> {
    Ok(ok(json!({ "user": user.public() })))
}

async fn handle_profile_update(pool: &PgPool, request: &RpcRequest, user: AccountRow) -> AppResult<RpcResponse> {
    let body = &request.body;
    let name = body
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let email = body
        .get("email")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_lowercase();
    let current_password = body
        .get("profile_current_password")
        .and_then(Value::as_str)
        .unwrap_or("");
    let mut errors = BTreeMap::new();
    if name.is_empty() {
        add_error(&mut errors, "name", "Informe seu nome.");
    } else if name.chars().count() > 255 {
        add_error(&mut errors, "name", "O nome pode ter no máximo 255 caracteres.");
    }
    if email.is_empty() {
        add_error(&mut errors, "email", "Informe seu e-mail.");
    } else if !is_email(&email) {
        add_error(&mut errors, "email", "Informe um e-mail válido.");
    }
    if current_password.is_empty() {
        add_error(&mut errors, "profile_current_password", "Confirme sua senha atual.");
    } else if !verify_password(current_password, &user.password) {
        add_error(&mut errors, "profile_current_password", "A senha atual está incorreta.");
    }
    if !email.is_empty() && is_email(&email) {
        let duplicate: i64 =
            crate::sqlx::query_scalar("SELECT count(*) FROM users WHERE lower(email) = $1 AND id <> $2")
                .bind(&email)
                .bind(user.id)
                .fetch_one(pool)
                .await?;
        if duplicate > 0 {
            add_error(&mut errors, "email", "Este e-mail já está em uso.");
        }
    }
    if !errors.is_empty() {
        return Err(validation(errors));
    }
    let now = now_db();
    crate::sqlx::query("UPDATE users SET name = $1, email = $2, updated_at = $3 WHERE id = $4")
        .bind(&name)
        .bind(&email)
        .bind(now)
        .bind(user.id)
        .execute(pool)
        .await?;
    Ok(ok(json!({ "status": "Perfil atualizado." })))
}

async fn handle_profile_password(pool: &PgPool, request: &RpcRequest, user: AccountRow) -> AppResult<RpcResponse> {
    rate_guard(&format!("password:{}", user.id), 5, 60)?;
    let body = &request.body;
    let current = body.get("current_password").and_then(Value::as_str).unwrap_or("");
    let password = body.get("password").and_then(Value::as_str).unwrap_or("");
    let confirmation = body
        .get("password_confirmation")
        .or_else(|| body.get("passwordConfirmation"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let mut errors = BTreeMap::new();
    if current.is_empty() {
        add_error(&mut errors, "current_password", "Confirme sua senha atual.");
    } else if !verify_password(current, &user.password) {
        add_error(&mut errors, "current_password", "A senha atual está incorreta.");
    }
    if password.is_empty() {
        add_error(&mut errors, "password", "Informe uma nova senha.");
    } else if password.len() < 8 {
        add_error(&mut errors, "password", "A senha precisa ter pelo menos 8 caracteres.");
    }
    if password != confirmation {
        add_error(&mut errors, "password", "As senhas não coincidem.");
        add_error(&mut errors, "password_confirmation", "As senhas não coincidem.");
    }
    if !errors.is_empty() {
        return Err(validation(errors));
    }
    let hash = hash_password(password)?;
    crate::sqlx::query("UPDATE users SET password = $1, remember_token = NULL, updated_at = $2 WHERE id = $3")
        .bind(&hash)
        .bind(now_db())
        .bind(user.id)
        .execute(pool)
        .await?;
    Ok(ok(json!({ "status": "Senha atualizada." })))
}

async fn handle_account_delete(pool: &PgPool, request: &RpcRequest, user: AccountRow) -> AppResult<RpcResponse> {
    rate_guard(&format!("delete-account:{}", user.id), 3, 60)?;
    let password = request.body.get("password").and_then(Value::as_str).unwrap_or("");
    let confirmation = request.body.get("confirmation").and_then(Value::as_str).unwrap_or("");
    let mut errors = BTreeMap::new();
    if password.is_empty() {
        add_error(&mut errors, "password", "Confirme sua senha.");
    } else if !verify_password(password, &user.password) {
        add_error(&mut errors, "password", "A senha está incorreta.");
    }
    if confirmation.trim().is_empty() {
        add_error(&mut errors, "confirmation", "Digite EXCLUIR para confirmar.");
    } else if confirmation.trim() != "EXCLUIR" {
        add_error(
            &mut errors,
            "confirmation",
            "Digite EXCLUIR, em maiúsculas, para confirmar a exclusão.",
        );
    }
    if !errors.is_empty() {
        return Err(validation(errors));
    }
    crate::sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user.id)
        .execute(pool)
        .await?;
    let mut response = ok(json!({
        "status": "Sua conta e seus dados foram excluídos.",
        "redirect": "/",
    }));
    response.clear_token = true;
    Ok(response)
}

async fn handle_home(pool: &PgPool, request: &RpcRequest) -> AppResult<RpcResponse> {
    let user = current_user(pool, request).await?;
    let (_, params) = parse_path(&request.path);
    let conversation_id = params.get("conversation").and_then(|value| value.parse::<i64>().ok());
    let (chat, authenticated, conversations) = match user {
        Some(user) => (
            if conversation_id.is_some() {
                ai_chat::load_for(pool, user.id, conversation_id).await?
            } else {
                None
            },
            true,
            ai_chat::conversations(pool, user.id).await.unwrap_or_default(),
        ),
        None => (None, false, Vec::new()),
    };
    let trending_cards = cards::featured(pool).await.unwrap_or_default();
    let trending_teams = competitive::partner_groups(pool).await?;
    let latest_news = news::listing(pool, "", "", "", 1, 1)
        .await
        .ok()
        .and_then(|listing| listing.items.into_iter().next());
    Ok(ok(json_body(HomeData {
        chat,
        authenticated,
        trending_cards,
        trending_teams,
        latest_news,
        conversations,
    })))
}

async fn handle_session(pool: &PgPool, request: &RpcRequest) -> AppResult<RpcResponse> {
    let user = current_user(pool, request).await?;
    let data = SessionData {
        authenticated: user.is_some(),
        user: user.as_ref().map(AccountRow::public),
        csrf_token: Some("dioxus".to_string()),
        status: None,
    };
    Ok(ok(json!(data)))
}

async fn handle_chat_get(pool: &PgPool, user: AccountRow) -> AppResult<RpcResponse> {
    let chat = ai_chat::load(pool, user.id).await?;
    Ok(ok(json!({ "chat": chat })))
}

const MAX_CHAT_MESSAGE_CHARS: usize = 2000;
const MAX_GUEST_HISTORY_MESSAGES: usize = 12;
const MAX_GUEST_HISTORY_MESSAGE_CHARS: usize = 4000;
const MAX_GUEST_HISTORY_TOTAL_CHARS: usize = 24000;

fn parse_chat_message(request: &RpcRequest) -> AppResult<String> {
    let message = request
        .body
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let mut errors = BTreeMap::new();
    if message.is_empty() {
        add_error(&mut errors, "message", "Escreva uma mensagem.");
    } else if message.chars().count() > MAX_CHAT_MESSAGE_CHARS {
        add_error(&mut errors, "message", "A mensagem pode ter no máximo 2000 caracteres.");
    }
    if !errors.is_empty() {
        return Err(validation(errors));
    }
    Ok(message)
}

fn parse_guest_history(value: Option<&Value>) -> AppResult<Vec<(String, String)>> {
    let items = match value {
        None | Some(Value::Null) => &[][..],
        Some(Value::Array(items)) => items.as_slice(),
        Some(_) => {
            let mut errors = BTreeMap::new();
            add_error(&mut errors, "history", "O histórico enviado é inválido.");
            return Err(validation(errors));
        }
    };
    let mut errors = BTreeMap::new();
    if items.len() > MAX_GUEST_HISTORY_MESSAGES {
        add_error(&mut errors, "history", "O histórico pode ter no máximo 12 mensagens.");
    }
    let mut history = Vec::with_capacity(items.len());
    let mut total_chars = 0usize;
    for item in items {
        let role = item.get("role").and_then(Value::as_str).unwrap_or("");
        let content = item.get("content").and_then(Value::as_str).unwrap_or("").trim();
        if !matches!(role, "user" | "assistant")
            || content.is_empty()
            || content.chars().count() > MAX_GUEST_HISTORY_MESSAGE_CHARS
        {
            add_error(&mut errors, "history", "O histórico contém mensagens inválidas.");
            break;
        }
        total_chars += content.chars().count();
        history.push((role.to_string(), content.to_string()));
    }
    if total_chars > MAX_GUEST_HISTORY_TOTAL_CHARS {
        add_error(&mut errors, "history", "O histórico enviado é grande demais.");
    }
    if !errors.is_empty() {
        return Err(validation(errors));
    }
    Ok(history)
}

async fn handle_chat_post(pool: &PgPool, request: &RpcRequest, user: AccountRow) -> AppResult<RpcResponse> {
    rate_guard(&format!("chat:{}", user.id), 10, 60)?;
    let message = parse_chat_message(request)?;
    let conversation_id = request.body.get("conversation_id").and_then(Value::as_i64);
    let id = ai_chat::send(pool, user.id, &message, conversation_id)
        .await
        .map_err(|error| {
            tracing::warn!(error = %error.message, "chat provider failed");
            AppError::new(
                502,
                "Não foi possível obter resposta do assistente agora. Tente novamente.",
            )
        })?;
    let chat = ai_chat::load_for(pool, user.id, Some(id)).await?;
    Ok(ok(json!({ "chat": chat })))
}

async fn handle_chat_guest(pool: &PgPool, request: &RpcRequest, client_key: &str) -> AppResult<RpcResponse> {
    rate_guard(&format!("chat-guest:{client_key}"), 8, 60)?;
    let message = parse_chat_message(request)?;
    let history = parse_guest_history(request.body.get("history"))?;
    let reply = ai_chat::guest_reply(pool, &message, &history).await.map_err(|error| {
        tracing::warn!(error = %error.message, "guest chat provider failed");
        AppError::new(
            502,
            "Não foi possível obter resposta do assistente agora. Tente novamente.",
        )
    })?;
    Ok(ok(json!(GuestChatResponse { reply })))
}

fn grading_ai_error(error: AppError) -> AppError {
    tracing::warn!(status = error.status, message = %error.message, "grading AI request failed");
    error
}

async fn handle_grading_identify(pool: &PgPool, request: &RpcRequest, user: AccountRow) -> AppResult<RpcResponse> {
    rate_guard(&format!("grading:{}", user.id), 6, 60)?;
    let scan = grading::identify_image(pool, &request.body)
        .await
        .map_err(grading_ai_error)?;
    Ok(ok(json_body(GradingIdentifyResponse { scan })))
}

async fn handle_grading_card_evaluate(pool: &PgPool, request: &RpcRequest, user: AccountRow) -> AppResult<RpcResponse> {
    rate_guard(&format!("grading:{}", user.id), 6, 60)?;
    let report = grading::evaluate_card(pool, user.id, &request.body)
        .await
        .map_err(grading_ai_error)?;
    Ok(ok(json_body(GradingReportResponse { report })))
}

async fn handle_grading_game_evaluate(pool: &PgPool, request: &RpcRequest, user: AccountRow) -> AppResult<RpcResponse> {
    rate_guard(&format!("grading:{}", user.id), 6, 60)?;
    let report = grading::evaluate_game(pool, user.id, &request.body)
        .await
        .map_err(grading_ai_error)?;
    Ok(ok(json_body(GradingReportResponse { report })))
}

async fn handle_grading_index(pool: &PgPool, user: AccountRow) -> AppResult<RpcResponse> {
    rate_guard("grading-history", 60, 60)?;
    let reports = grading::list_reports(pool, user.id).await?;
    Ok(ok(json_body(GradingHistoryData { reports })))
}

async fn handle_grading_show(pool: &PgPool, user: AccountRow, id: &str) -> AppResult<RpcResponse> {
    rate_guard("grading-history", 60, 60)?;
    let id: i64 = decode_segment(id)
        .parse()
        .map_err(|_| AppError::new(404, "Laudo não encontrado."))?;
    let report = grading::load_report(pool, user.id, id).await?;
    Ok(ok(json_body(GradingReportResponse { report })))
}

async fn handle_grading_certificate(pool: &PgPool, code: &str) -> AppResult<RpcResponse> {
    rate_guard("grading-certificate", 120, 60)?;
    let report = grading::load_certificate(pool, &decode_segment(code)).await?;
    Ok(ok(json_body(GradingCertificateResponse { report })))
}

async fn handle_pokedex_index(pool: &PgPool, params: &BTreeMap<String, String>) -> AppResult<RpcResponse> {
    rate_guard("search", 60, 60)?;
    let query = params.get("q").cloned().unwrap_or_default();
    let listing = pokedex::listing(pool, &query, 1, 2000).await?;
    Ok(ok(json_body(PokedexIndexData {
        listing,
        q: query.trim().to_string(),
    })))
}

async fn handle_pokedex_show(pool: &PgPool, name: &str) -> AppResult<RpcResponse> {
    let name = decode_segment(name);
    match pokedex::find(pool, &name).await? {
        Some(pokemon) => {
            let related_cards = cards::by_name(pool, &pokemon.name).await.unwrap_or_default();
            Ok(ok(json_body(PokemonShowData { pokemon, related_cards })))
        }
        None => Err(AppError::new(404, "Pokémon não encontrado.")),
    }
}

async fn handle_cards_index(pool: &PgPool, params: &BTreeMap<String, String>) -> AppResult<RpcResponse> {
    rate_guard("search", 60, 60)?;
    let query = params.get("q").cloned().unwrap_or_default();
    let set = params.get("set").cloned().unwrap_or_default();
    let domain = cards::Domain::from_param(params.get("domain").map(String::as_str).unwrap_or("tcg"));
    let page = parse_page(params);
    let listing = if set.trim().is_empty() {
        cards::listing(pool, domain, &query, page, 60).await?
    } else {
        cards::set_listing(pool, domain, set.trim(), page, 60).await?
    };
    Ok(ok(json_body(CardsIndexData {
        listing,
        q: query.trim().to_string(),
    })))
}

async fn handle_cards_sets(pool: &PgPool, params: &BTreeMap<String, String>) -> AppResult<RpcResponse> {
    rate_guard("search", 60, 60)?;
    let domain = cards::Domain::from_param(params.get("domain").map(String::as_str).unwrap_or("tcg"));
    let sets = cards::sets(pool, domain).await?;
    Ok(ok(json_body(CardSetsData {
        sets,
        domain: domain.as_str().to_string(),
    })))
}

async fn handle_cards_show(pool: &PgPool, id: &str) -> AppResult<RpcResponse> {
    let id = decode_segment(id);
    match cards::detail(pool, &id).await? {
        Some(card) => Ok(ok(json_body(CardShowData { card }))),
        None => Err(AppError::new(404, "Carta não encontrada.")),
    }
}

async fn handle_search(pool: &PgPool, params: &BTreeMap<String, String>) -> AppResult<RpcResponse> {
    rate_guard("search", 60, 60)?;
    let query = params.get("q").cloned().unwrap_or_default();
    let results = search::search(pool, &query).await?;
    Ok(ok(json_body(SearchIndexData {
        query: query.trim().to_string(),
        results,
    })))
}

async fn handle_news_index(pool: &PgPool, params: &BTreeMap<String, String>) -> AppResult<RpcResponse> {
    let source = params.get("source").cloned().unwrap_or_default();
    let from = params.get("from").cloned().unwrap_or_default();
    let to = params.get("to").cloned().unwrap_or_default();
    let page = parse_page(params);
    let listing = news::listing(pool, &source, &from, &to, page, 12).await?;
    let sources = news::sources(pool).await?;
    Ok(ok(json_body(NewsIndexData {
        listing,
        sources,
        filters: NewsFilters { source, from, to },
    })))
}

async fn handle_news_show(pool: &PgPool, slug: &str) -> AppResult<RpcResponse> {
    let slug = decode_segment(slug);
    match news::detail(pool, &slug).await? {
        Some(article) => Ok(ok(json_body(NewsShowData { article }))),
        None => Err(AppError::new(404, "Notícia não encontrada.")),
    }
}

async fn handle_competitive_index(pool: &PgPool, params: &BTreeMap<String, String>) -> AppResult<RpcResponse> {
    let filters = CompetitiveFilters {
        generation: params.get("generation").cloned().unwrap_or_default(),
        format: params.get("format").cloned().unwrap_or_default(),
        month: params.get("month").cloned().unwrap_or_default(),
        rating: params.get("rating").cloned().unwrap_or_default(),
    };
    let data = competitive::index(
        pool,
        &filters.generation,
        &filters.format,
        &filters.month,
        &filters.rating,
    )
    .await?;
    Ok(ok(json!(CompetitiveIndexResponse { data, filters })))
}

async fn handle_competitive_show(pool: &PgPool, id: &str) -> AppResult<RpcResponse> {
    let id: i64 = decode_segment(id)
        .parse()
        .map_err(|_| AppError::new(404, "Registro competitivo não encontrado."))?;
    match competitive::detail(pool, id).await? {
        Some(data) => Ok(ok(json_body(CompetitiveShowData { data }))),
        None => Err(AppError::new(404, "Registro competitivo não encontrado.")),
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
struct SpreadInput {
    #[serde(default)]
    hp: i32,
    #[serde(default)]
    atk: i32,
    #[serde(default)]
    def: i32,
    #[serde(default)]
    spa: i32,
    #[serde(default)]
    spd: i32,
    #[serde(default)]
    spe: i32,
}

impl SpreadInput {
    fn into_spread(self) -> Spread {
        Spread {
            hp: self.hp,
            atk: self.atk,
            def: self.def,
            spa: self.spa,
            spd: self.spd,
            spe: self.spe,
        }
    }

    fn total(&self) -> i32 {
        self.hp + self.atk + self.def + self.spa + self.spd + self.spe
    }
}

#[derive(Debug, Deserialize, Default)]
struct TeamSlotInput {
    #[serde(default)]
    species: String,
    #[serde(default)]
    ability: String,
    #[serde(default)]
    item: String,
    #[serde(default)]
    nature: String,
    #[serde(default)]
    moves: Vec<String>,
    #[serde(default)]
    evs: SpreadInput,
    #[serde(default)]
    ivs: SpreadInput,
}

#[derive(Debug, Deserialize, Default)]
struct TeamInput {
    #[serde(default)]
    name: String,
    #[serde(default)]
    format: String,
    #[serde(default)]
    slots: Vec<TeamSlotInput>,
}

async fn validate_team_input(pool: &PgPool, input: &TeamInput) -> AppResult<Option<teams::TeamDraft>> {
    let mut errors = BTreeMap::new();
    let name = input.name.trim().to_string();
    if name.is_empty() {
        add_error(&mut errors, "name", "Informe um nome para o time.");
    } else if name.chars().count() > 80 {
        add_error(&mut errors, "name", "O nome pode ter no máximo 80 caracteres.");
    }
    let format = input.format.trim().to_string();
    if format.is_empty() {
        add_error(&mut errors, "format", "Informe o formato do time.");
    } else if !teams::format_exists(pool, &format).await? {
        add_error(&mut errors, "format", "Escolha um formato válido.");
    }
    if input.slots.is_empty() {
        add_error(&mut errors, "slots", "Adicione pelo menos um Pokémon.");
    } else if input.slots.len() > 6 {
        add_error(&mut errors, "slots", "Use no máximo 6 Pokémon.");
    }
    let bans = if format.is_empty() {
        Vec::new()
    } else {
        teams::banned(pool, &format).await?
    };
    let banned_species: HashSet<String> = bans
        .iter()
        .filter(|ban| ban.kind == "pokemon")
        .map(|ban| ban.name.to_lowercase())
        .collect();
    let banned_items: HashSet<String> = bans
        .iter()
        .filter(|ban| ban.kind == "item")
        .map(|ban| ban.name.to_lowercase())
        .collect();
    let item_clause = format.to_lowercase().contains("vgc") || format.to_lowercase().contains("doubles");
    let mut species_seen = HashSet::new();
    let mut items_seen = HashSet::new();
    let mut slots = Vec::with_capacity(input.slots.len());

    for (index, slot) in input.slots.iter().enumerate() {
        let prefix = format!("slots.{index}");
        let species = slot.species.trim().to_string();
        let ability = slot.ability.trim().to_string();
        let item = slot.item.trim().to_string();
        let nature = slot.nature.trim().to_string();
        if species.is_empty() {
            add_error(&mut errors, &format!("{prefix}.species"), "Selecione um Pokémon.");
        } else if !teams::pokemon_exists(pool, &species).await? {
            add_error(&mut errors, &format!("{prefix}.species"), "Pokémon inválido.");
        }
        if ability.is_empty() {
            add_error(&mut errors, &format!("{prefix}.ability"), "Informe a habilidade.");
        } else if ability.chars().count() > 80 {
            add_error(
                &mut errors,
                &format!("{prefix}.ability"),
                "Use no máximo 80 caracteres.",
            );
        }
        if item.is_empty() {
            add_error(&mut errors, &format!("{prefix}.item"), "Informe o item.");
        } else if item.chars().count() > 80 {
            add_error(&mut errors, &format!("{prefix}.item"), "Use no máximo 80 caracteres.");
        }
        if nature.is_empty() {
            add_error(&mut errors, &format!("{prefix}.nature"), "Informe a natureza.");
        } else if nature.chars().count() > 40 {
            add_error(&mut errors, &format!("{prefix}.nature"), "Use no máximo 40 caracteres.");
        }
        let moves: Vec<String> = slot
            .moves
            .iter()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .collect();
        if moves.is_empty() || moves.len() > 4 {
            add_error(&mut errors, &format!("{prefix}.moves"), "Informe de 1 a 4 moves.");
        } else if moves.iter().any(|value| value.chars().count() > 60) {
            add_error(
                &mut errors,
                &format!("{prefix}.moves"),
                "Use no máximo 60 caracteres por move.",
            );
        }
        for value in [
            slot.evs.hp,
            slot.evs.atk,
            slot.evs.def,
            slot.evs.spa,
            slot.evs.spd,
            slot.evs.spe,
        ] {
            if !(0..=252).contains(&value) {
                add_error(
                    &mut errors,
                    &format!("{prefix}.evs"),
                    "Cada EV deve ficar entre 0 e 252.",
                );
                break;
            }
        }
        if slot.evs.total() > 508 {
            add_error(
                &mut errors,
                &format!("{prefix}.evs"),
                "A soma dos EVs deve ser no máximo 508.",
            );
        }
        for value in [
            slot.ivs.hp,
            slot.ivs.atk,
            slot.ivs.def,
            slot.ivs.spa,
            slot.ivs.spd,
            slot.ivs.spe,
        ] {
            if !(0..=31).contains(&value) {
                add_error(
                    &mut errors,
                    &format!("{prefix}.ivs"),
                    "Cada IV deve ficar entre 0 e 31.",
                );
                break;
            }
        }
        let species_key = species.to_lowercase();
        let item_key = item.to_lowercase();
        if !species.is_empty() && !species_seen.insert(species_key.clone()) {
            add_error(
                &mut errors,
                &format!("{prefix}.species"),
                "Cláusula de espécie: use no máximo um Pokémon de cada espécie.",
            );
        }
        if banned_species.contains(&species_key) {
            add_error(
                &mut errors,
                &format!("{prefix}.species"),
                &format!("{species} está banido neste formato."),
            );
        }
        if item_clause && !item.is_empty() && !items_seen.insert(item_key.clone()) {
            add_error(
                &mut errors,
                &format!("{prefix}.item"),
                "Cláusula de item: cada item pode aparecer uma única vez.",
            );
        }
        if banned_items.contains(&item_key) {
            add_error(
                &mut errors,
                &format!("{prefix}.item"),
                &format!("{item} está banido neste formato."),
            );
        }
        slots.push(teams::SlotDraft {
            species,
            ability,
            item,
            nature,
            moves,
            evs: slot.evs.clone().into_spread(),
            ivs: slot.ivs.clone().into_spread(),
        });
    }
    if !errors.is_empty() {
        return Err(validation(errors));
    }
    Ok(Some(teams::TeamDraft { name, format, slots }))
}

async fn handle_teams_index(pool: &PgPool, user: AccountRow) -> AppResult<RpcResponse> {
    let teams = teams::list(pool, user.id).await?;
    Ok(ok(json!(TeamsIndexData { teams })))
}

async fn handle_team_new(pool: &PgPool, request: &RpcRequest, user: AccountRow) -> AppResult<RpcResponse> {
    if request.method == "GET" {
        let options = teams::options(pool).await?;
        return Ok(ok(json!(TeamFormData { options, team: None })));
    }
    rate_guard(&format!("teams:{}", user.id), 10, 60)?;
    let input: TeamInput =
        serde_json::from_value(request.body.clone()).map_err(|_| AppError::new(422, "Dados do time inválidos."))?;
    let draft = validate_team_input(pool, &input)
        .await?
        .ok_or_else(|| AppError::new(422, "Dados do time inválidos."))?;
    let team_id = teams::create(pool, user.id, &draft).await?;
    Ok(ok(json!({
        "status": "Time criado.",
        "redirect": format!("/times/{team_id}"),
    })))
}

async fn handle_team_item(
    pool: &PgPool,
    request: &RpcRequest,
    user: AccountRow,
    team_id: i64,
    analysis: bool,
) -> AppResult<RpcResponse> {
    let Some((team, owner)) = teams::view_for_request(pool, team_id).await? else {
        return Err(AppError::new(404, "Time não encontrado."));
    };
    if owner != user.id {
        return Err(AppError::new(403, "Você não tem permissão para acessar este time."));
    }
    match (request.method.as_str(), analysis) {
        ("GET", true) => {
            let analysis = damage::analyze(pool, &team).await?;
            let pokemon = teams::options(pool).await?.pokemon;
            Ok(ok(json!(TeamAnalysisData {
                team,
                analysis,
                pokemon,
                result: None,
            })))
        }
        ("POST", true) => {
            rate_guard(&format!("team-analysis:{}", user.id), 30, 60)?;
            let input = DamageInput::from_body(&request.body)?;
            let mut errors = BTreeMap::new();
            let Some(slot) = team.slots.iter().find(|slot| slot.slot == input.slot) else {
                add_error(&mut errors, "slot", "Escolha um slot válido do time.");
                return Err(validation(errors));
            };
            if !slot
                .moves
                .iter()
                .any(|move_name| move_name.eq_ignore_ascii_case(&input.move_name))
            {
                add_error(
                    &mut errors,
                    "move_name",
                    "Escolha um move que esteja no slot selecionado.",
                );
            }
            if !teams::pokemon_exists(pool, &input.defender).await? {
                add_error(&mut errors, "defender", "Pokémon defensor inválido.");
            }
            let weather = input.weather.trim().to_lowercase();
            if !matches!(weather.as_str(), "" | "none" | "sun" | "rain" | "sand" | "snow") {
                add_error(&mut errors, "weather", "Clima inválido.");
            }
            let terrain = input.terrain.trim().to_lowercase();
            if !matches!(
                terrain.as_str(),
                "" | "none" | "electric" | "grassy" | "psychic" | "misty"
            ) {
                add_error(&mut errors, "terrain", "Terreno inválido.");
            }
            if !errors.is_empty() {
                return Err(validation(errors));
            }
            let result = damage::calculate(
                pool,
                slot,
                &input.defender,
                &input.move_name,
                if weather.is_empty() { "none" } else { &weather },
                if terrain.is_empty() { "none" } else { &terrain },
                input.critical,
            )
            .await?;
            let analysis = damage::analyze(pool, &team).await?;
            let pokemon = teams::options(pool).await?.pokemon;
            Ok(ok(json!(TeamAnalysisData {
                team,
                analysis,
                pokemon,
                result: Some(result),
            })))
        }
        ("GET", false) => {
            if request.path.ends_with("/edit") {
                let options = teams::options(pool).await?;
                return Ok(ok(json!(TeamFormData {
                    options,
                    team: Some(team),
                })));
            }
            Ok(ok(json!(TeamShowData { team })))
        }
        ("PUT", false) => {
            rate_guard(&format!("teams:{}", user.id), 10, 60)?;
            let input: TeamInput = serde_json::from_value(request.body.clone())
                .map_err(|_| AppError::new(422, "Dados do time inválidos."))?;
            let draft = validate_team_input(pool, &input)
                .await?
                .ok_or_else(|| AppError::new(422, "Dados do time inválidos."))?;
            teams::update(pool, team_id, &draft).await?;
            Ok(ok(json!({
                "status": "Time atualizado.",
                "redirect": format!("/times/{team_id}"),
            })))
        }
        ("DELETE", false) => {
            rate_guard(&format!("teams:{}", user.id), 10, 60)?;
            teams::delete(pool, team_id).await?;
            Ok(ok(json!({
                "status": "Time excluído.",
                "redirect": "/times",
            })))
        }
        _ => Err(AppError::new(405, "Método não permitido.")),
    }
}

struct DamageInput {
    slot: i32,
    move_name: String,
    defender: String,
    weather: String,
    terrain: String,
    critical: bool,
}

impl DamageInput {
    fn from_body(body: &Value) -> AppResult<Self> {
        let slot = body.get("slot").and_then(Value::as_i64).ok_or_else(|| {
            let mut errors = BTreeMap::new();
            add_error(&mut errors, "slot", "Escolha um slot válido do time.");
            validation(errors)
        })? as i32;
        if !(0..=5).contains(&slot) {
            let mut errors = BTreeMap::new();
            add_error(&mut errors, "slot", "Escolha um slot válido do time.");
            return Err(validation(errors));
        }
        let move_name = body
            .get("move_name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let defender = body
            .get("defender")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let mut errors = BTreeMap::new();
        if move_name.is_empty() {
            add_error(&mut errors, "move_name", "Informe o move.");
        } else if move_name.chars().count() > 60 {
            add_error(&mut errors, "move_name", "Use no máximo 60 caracteres.");
        }
        if defender.is_empty() {
            add_error(&mut errors, "defender", "Informe o defensor.");
        }
        if !errors.is_empty() {
            return Err(validation(errors));
        }
        Ok(Self {
            slot,
            move_name,
            defender,
            weather: body.get("weather").and_then(Value::as_str).unwrap_or("").to_string(),
            terrain: body.get("terrain").and_then(Value::as_str).unwrap_or("").to_string(),
            critical: body.get("critical").and_then(Value::as_bool).unwrap_or(false),
        })
    }
}

async fn handle_public_team(pool: &PgPool, token: &str) -> AppResult<RpcResponse> {
    let token = decode_segment(token);
    match teams::public_view(pool, &token).await? {
        Some(team) => Ok(ok(json!(PublicTeamData { team }))),
        None => Err(AppError::new(404, "Time não encontrado.")),
    }
}

fn article_from_row(row: &crate::sqlx::postgres::PgRow) -> AdminArticle {
    AdminArticle {
        id: row.get("id"),
        title: row.get("title"),
        slug: row.get("slug"),
        url: row.get("url"),
        status: row.get("status"),
        source_name: row.get("source_name"),
        published_at: format_timestamp(row.get("published_at")),
        summary: row.get("summary"),
        review_note: row.get("review_note"),
        reviewed_at: format_optional_timestamp(row.get("reviewed_at")),
    }
}

async fn handle_admin_index(pool: &PgPool) -> AppResult<RpcResponse> {
    let sources = crate::sqlx::query(
        "SELECT id, name, slug, feed_url, site_url, language, active, last_fetched_at, created_at, updated_at
         FROM news_sources ORDER BY name",
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(|row| news::news_source(&row))
    .collect::<Vec<_>>();
    let drafts = crate::sqlx::query(
        "SELECT a.id, a.title, a.slug, a.url, a.status, COALESCE(s.name, 'Fonte removida') AS source_name,
         a.published_at, a.summary, a.review_note, a.reviewed_at
         FROM news_articles a LEFT JOIN news_sources s ON s.id = a.source_id
         WHERE a.status = 'draft' ORDER BY a.published_at DESC",
    )
    .fetch_all(pool)
    .await?
    .iter()
    .map(article_from_row)
    .collect();
    let recent = crate::sqlx::query(
        "SELECT a.id, a.title, a.slug, a.url, a.status, COALESCE(s.name, 'Fonte removida') AS source_name,
         a.published_at, a.summary, a.review_note, a.reviewed_at
         FROM news_articles a LEFT JOIN news_sources s ON s.id = a.source_id
         WHERE a.status IN ('published', 'rejected')
         ORDER BY a.reviewed_at DESC NULLS LAST LIMIT 20",
    )
    .fetch_all(pool)
    .await?
    .iter()
    .map(article_from_row)
    .collect();
    let runs = crate::sqlx::query(
        "SELECT id, source_id, status, started_at, finished_at, items_found, created_count,
         skipped_count, failed_count, error
         FROM news_ingestion_runs ORDER BY started_at DESC LIMIT 30",
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(|row| NewsIngestionRun {
        id: row.get("id"),
        source_id: row.get("source_id"),
        status: row.get("status"),
        started_at: format_timestamp(row.get("started_at")),
        finished_at: format_optional_timestamp(row.get("finished_at")),
        items_found: row.get("items_found"),
        created_count: row.get("created_count"),
        skipped_count: row.get("skipped_count"),
        failed_count: row.get("failed_count"),
        error: row.get("error"),
    })
    .collect();
    Ok(ok(json_body(AdminNewsIndexData {
        sources,
        drafts,
        recent,
        runs,
    })))
}

async fn handle_admin_show(pool: &PgPool, article_id: i64) -> AppResult<RpcResponse> {
    let row = crate::sqlx::query(
        "SELECT id, source_id, title, slug, url, summary, content, image_url, author, published_at,
         status, review_note, reviewed_at
         FROM news_articles WHERE id = $1",
    )
    .bind(article_id)
    .fetch_optional(pool)
    .await?;
    let Some(row) = row else {
        return Err(AppError::new(404, "Notícia não encontrada."));
    };
    let source_id: i64 = row.get("source_id");
    let source_row = crate::sqlx::query(
        "SELECT id, name, slug, feed_url, site_url, language, active, last_fetched_at, created_at, updated_at
         FROM news_sources WHERE id = $1",
    )
    .bind(source_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::new(404, "Fonte não encontrada."))?;
    let source = news::news_source(&source_row);
    let reviews = crate::sqlx::query(
        "SELECT r.decision, r.note, COALESCE(u.name, 'Usuário #' || r.reviewer_id) AS reviewer_name, r.created_at
         FROM news_reviews r LEFT JOIN users u ON u.id = r.reviewer_id
         WHERE r.article_id = $1 ORDER BY r.created_at DESC",
    )
    .bind(article_id)
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(|row| AdminReviewEntry {
        decision: row.get("decision"),
        note: row.get("note"),
        reviewer_name: row.get("reviewer_name"),
        created_at: format_timestamp(row.get("created_at")),
    })
    .collect();
    let article = AdminNewsArticle {
        id: row.get("id"),
        title: row.get("title"),
        slug: row.get("slug"),
        url: row.get("url"),
        summary: row.get("summary"),
        content: row.get("content"),
        image_url: row.get("image_url"),
        author: row.get("author"),
        published_at: format_timestamp(row.get("published_at")),
        status: row.get("status"),
        review_note: row.get("review_note"),
        reviewed_at: format_optional_timestamp(row.get("reviewed_at")),
    };
    Ok(ok(json_body(AdminNewsShowData {
        article,
        source,
        reviews,
    })))
}

async fn handle_admin_decision(
    pool: &PgPool,
    request: &RpcRequest,
    article_id: i64,
    publish: bool,
    admin: AccountRow,
) -> AppResult<RpcResponse> {
    let note = request
        .body
        .get("note")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("")
        .to_string();
    let mut errors = BTreeMap::new();
    if !publish && note.is_empty() {
        add_error(&mut errors, "note", "Explique o motivo da rejeição.");
    }
    if note.chars().count() > 500 {
        add_error(&mut errors, "note", "Use no máximo 500 caracteres.");
    }
    if !errors.is_empty() {
        return Err(validation(errors));
    }
    let exists: i64 = crate::sqlx::query_scalar("SELECT count(*) FROM news_articles WHERE id = $1")
        .bind(article_id)
        .fetch_one(pool)
        .await?;
    if exists == 0 {
        return Err(AppError::new(404, "Notícia não encontrada."));
    }
    let now = now_db();
    let status = if publish { "published" } else { "rejected" };
    let note_value = if note.is_empty() { None } else { Some(note.as_str()) };
    let mut tx = pool.begin().await?;
    crate::sqlx::query(
        "UPDATE news_articles SET status = $1, reviewed_by = $2, reviewed_at = $3, review_note = $4, updated_at = $3
         WHERE id = $5",
    )
    .bind(status)
    .bind(admin.id)
    .bind(now)
    .bind(note_value)
    .bind(article_id)
    .execute(&mut *tx)
    .await?;
    crate::sqlx::query(
        "INSERT INTO news_reviews (article_id, reviewer_id, decision, note, created_at)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(article_id)
    .bind(admin.id)
    .bind(status)
    .bind(note_value)
    .bind(now)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    if publish {
        let pool_clone = pool.clone();
        tokio::spawn(async move {
            if let Err(error) = rag::index_all(&pool_clone).await {
                tracing::warn!(error = %error.message, "failed to index published news");
            }
        });
    }
    Ok(ok(json!({
        "status": if publish { "Notícia publicada." } else { "Notícia rejeitada." },
    })))
}

async fn handle_admin_source_add(pool: &PgPool, request: &RpcRequest) -> AppResult<RpcResponse> {
    let name = request
        .body
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let feed_url = request
        .body
        .get("feed_url")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let site_url = request
        .body
        .get("site_url")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let mut errors = BTreeMap::new();
    if name.is_empty() {
        add_error(&mut errors, "name", "Informe o nome da fonte.");
    } else if name.chars().count() > 255 {
        add_error(&mut errors, "name", "Use no máximo 255 caracteres.");
    }
    if feed_url.is_empty() {
        add_error(&mut errors, "feed_url", "Informe a URL do feed.");
    } else if !is_http_url(&feed_url) {
        add_error(&mut errors, "feed_url", "Informe uma URL de feed válida.");
    } else if !news_ingest::is_safe_public_url(&feed_url) {
        add_error(
            &mut errors,
            "feed_url",
            "Informe uma URL pública HTTP(S); endereços internos não são permitidos.",
        );
    }
    if !site_url.is_empty() && !is_http_url(&site_url) {
        add_error(&mut errors, "site_url", "Informe uma URL de site válida.");
    }
    if !errors.is_empty() {
        return Err(validation(errors));
    }
    let base = news_ingest::slugify(&name);
    let mut slug = base.clone();
    let mut attempt = 2;
    loop {
        let exists: i64 = crate::sqlx::query_scalar("SELECT count(*) FROM news_sources WHERE slug = $1")
            .bind(&slug)
            .fetch_one(pool)
            .await?;
        if exists == 0 {
            break;
        }
        slug = format!("{base}-{attempt}");
        attempt += 1;
    }
    let now = now_db();
    crate::sqlx::query(
        "INSERT INTO news_sources (name, slug, feed_url, site_url, language, active, last_fetched_at, created_at, updated_at)
         VALUES ($1, $2, $3, $4, 'pt-BR', true, NULL, $5, $5)",
    )
    .bind(&name)
    .bind(&slug)
    .bind(&feed_url)
    .bind(if site_url.is_empty() { None } else { Some(site_url.as_str()) })
    .bind(now)
    .execute(pool)
    .await?;
    Ok(ok(json!({ "status": "Fonte cadastrada." })))
}

async fn handle_admin_retry(pool: &PgPool, source_id: i64) -> AppResult<RpcResponse> {
    let exists: i64 = crate::sqlx::query_scalar("SELECT count(*) FROM news_sources WHERE id = $1")
        .bind(source_id)
        .fetch_one(pool)
        .await?;
    if exists == 0 {
        return Err(AppError::new(404, "Fonte de notícias não encontrada."));
    }
    let pool_clone = pool.clone();
    tokio::spawn(async move {
        if let Err(error) = news_ingest::run_source(&pool_clone, source_id).await {
            tracing::warn!(error = %error.message, "news ingestion retry failed");
        }
    });
    Ok(ok(json!({ "status": "Ingestão reenfileirada." })))
}

fn json_body<T: serde::Serialize>(value: T) -> Value {
    serde_json::to_value(value).unwrap_or(Value::Null)
}

async fn dispatch_inner(pool: &PgPool, request: RpcRequest, client_key: &str) -> AppResult<RpcResponse> {
    let (path, params) = parse_path(&request.path);
    let method = request.method.to_uppercase();
    let request = RpcRequest {
        method: method.clone(),
        path: request.path,
        body: request.body,
        token: request.token,
    };

    match (method.as_str(), path.as_str()) {
        ("GET", "/api/session") => handle_session(pool, &request).await,
        ("GET", "/api/home") => handle_home(pool, &request).await,
        ("POST", "/api/register") => handle_register(pool, &request).await,
        ("POST", "/api/login") => handle_login(pool, &request).await,
        ("POST", "/api/logout") => handle_logout(pool, &request).await,
        ("GET", "/api/pokedex") => handle_pokedex_index(pool, &params).await,
        ("GET", path) if path.starts_with("/api/resumo/") => {
            rate_guard("search", 60, 60)?;
            let pokemon = pokedex::summary(pool, &path[12..])
                .await?
                .ok_or_else(|| AppError::new(404, "Pokémon não encontrado."))?;
            Ok(ok(json_body(pokemon)))
        }
        ("GET", "/api/cartas") => handle_cards_index(pool, &params).await,
        ("GET", "/api/cartas/colecoes") => handle_cards_sets(pool, &params).await,
        ("GET", "/api/buscar") => handle_search(pool, &params).await,
        ("GET", "/api/noticias") => handle_news_index(pool, &params).await,
        ("GET", "/api/competitivo") => handle_competitive_index(pool, &params).await,
        ("GET", "/api/chat") => {
            let user = require_user(pool, &request).await?;
            handle_chat_get(pool, user).await
        }
        ("POST", "/api/chat") => {
            let user = require_user(pool, &request).await?;
            handle_chat_post(pool, &request, user).await
        }
        ("POST", "/api/chat/guest") => handle_chat_guest(pool, &request, client_key).await,
        ("POST", "/api/grading/identify") => {
            let user = require_user(pool, &request).await?;
            handle_grading_identify(pool, &request, user).await
        }
        ("POST", "/api/grading/card/evaluate") => {
            let user = require_user(pool, &request).await?;
            handle_grading_card_evaluate(pool, &request, user).await
        }
        ("POST", "/api/grading/game/evaluate") => {
            let user = require_user(pool, &request).await?;
            handle_grading_game_evaluate(pool, &request, user).await
        }
        ("GET", "/api/grading") => {
            let user = require_user(pool, &request).await?;
            handle_grading_index(pool, user).await
        }
        ("GET", "/api/profile") => {
            let user = require_user(pool, &request).await?;
            handle_profile_get(user).await
        }
        ("POST", "/api/profile") => {
            rate_guard("profile", 10, 60)?;
            let user = require_user(pool, &request).await?;
            handle_profile_update(pool, &request, user).await
        }
        ("POST", "/api/profile/password") => {
            let user = require_user(pool, &request).await?;
            handle_profile_password(pool, &request, user).await
        }
        ("POST", "/api/account/delete") => {
            let user = require_user(pool, &request).await?;
            handle_account_delete(pool, &request, user).await
        }
        ("GET", "/api/teams") => {
            let user = require_user(pool, &request).await?;
            handle_teams_index(pool, user).await
        }
        ("GET", "/api/teams/new") => {
            let user = require_user(pool, &request).await?;
            handle_team_new(pool, &request, user).await
        }
        ("POST", "/api/teams") => {
            let user = require_user(pool, &request).await?;
            handle_team_new(pool, &request, user).await
        }
        ("GET", "/api/admin/news") => {
            require_admin(pool, &request).await?;
            handle_admin_index(pool).await
        }
        ("POST", "/api/admin/sources") => {
            require_admin(pool, &request).await?;
            rate_guard("admin-sources", 10, 60)?;
            handle_admin_source_add(pool, &request).await
        }
        _ => dispatch_prefixed(pool, &request, &path, &method).await,
    }
}

async fn dispatch_prefixed(pool: &PgPool, request: &RpcRequest, path: &str, method: &str) -> AppResult<RpcResponse> {
    if method == "GET" {
        if let Some(rest) = path.strip_prefix("/api/grading/") {
            let user = require_user(pool, request).await?;
            return handle_grading_show(pool, user, rest).await;
        }
        if let Some(rest) = path.strip_prefix("/api/certificados/") {
            return handle_grading_certificate(pool, rest).await;
        }
        if let Some(rest) = path.strip_prefix("/api/pokedex/") {
            return handle_pokedex_show(pool, rest).await;
        }
        if let Some(rest) = path.strip_prefix("/api/cartas/") {
            return handle_cards_show(pool, rest).await;
        }
        if let Some(rest) = path.strip_prefix("/api/noticias/") {
            return handle_news_show(pool, rest).await;
        }
        if let Some(rest) = path.strip_prefix("/api/competitivo/") {
            return handle_competitive_show(pool, rest).await;
        }
        if let Some(rest) = path.strip_prefix("/api/times/publico/") {
            return handle_public_team(pool, rest).await;
        }
        if let Some(rest) = path.strip_prefix("/api/teams/") {
            let user = require_user(pool, request).await?;
            let parts: Vec<&str> = rest.split('/').collect();
            if parts.len() == 2
                && parts[1] == "analysis"
                && let Ok(team_id) = parts[0].parse::<i64>()
            {
                return handle_team_item(pool, request, user, team_id, true).await;
            }
            if let Ok(team_id) = parts[0].parse::<i64>() {
                if parts.len() == 1 {
                    return handle_team_item(pool, request, user, team_id, false).await;
                }
                if parts.len() == 2 && parts[1] == "edit" {
                    return handle_team_item(pool, request, user, team_id, false).await;
                }
            }
        }
        if let Some(rest) = path.strip_prefix("/api/admin/news/") {
            require_admin(pool, request).await?;
            if let Ok(article_id) = rest.parse::<i64>() {
                return handle_admin_show(pool, article_id).await;
            }
        }
    }
    if method == "POST" {
        if let Some(rest) = path.strip_prefix("/api/teams/") {
            let user = require_user(pool, request).await?;
            let parts: Vec<&str> = rest.split('/').collect();
            if parts.len() == 2
                && parts[1] == "analysis"
                && let Ok(team_id) = parts[0].parse::<i64>()
            {
                return handle_team_item(pool, request, user, team_id, true).await;
            }
        }
        if let Some(rest) = path.strip_prefix("/api/admin/news/") {
            let admin = require_admin(pool, request).await?;
            rate_guard("admin-writes", 30, 60)?;
            let parts: Vec<&str> = rest.split('/').collect();
            if parts.len() == 2
                && let Ok(article_id) = parts[0].parse::<i64>()
            {
                match parts[1] {
                    "publish" => {
                        return handle_admin_decision(pool, request, article_id, true, admin).await;
                    }
                    "reject" => {
                        return handle_admin_decision(pool, request, article_id, false, admin).await;
                    }
                    _ => {}
                }
            }
        }
        if let Some(rest) = path.strip_prefix("/api/admin/sources/") {
            require_admin(pool, request).await?;
            rate_guard("admin-retry", 10, 60)?;
            if let Some(id) = rest.strip_suffix("/retry").and_then(|id| id.parse::<i64>().ok()) {
                return handle_admin_retry(pool, id).await;
            }
        }
    }
    if (method == "PUT" || method == "DELETE")
        && let Some(rest) = path.strip_prefix("/api/teams/")
    {
        let user = require_user(pool, request).await?;
        if let Ok(team_id) = rest.parse::<i64>() {
            return handle_team_item(pool, request, user, team_id, false).await;
        }
    }
    Err(AppError::new(404, "Rota não encontrada."))
}

pub async fn dispatch(request: RpcRequest, client_key: &str) -> RpcResponse {
    let pool = db();
    match dispatch_inner(&pool, request, client_key).await {
        Ok(response) => response,
        Err(error) => error_response(error),
    }
}

pub async fn account_export(token: Option<String>) -> String {
    let pool = db();
    match account_export_inner(&pool, token).await {
        Ok(body) => body,
        Err(error) => error.body().to_string(),
    }
}

async fn account_export_inner(pool: &PgPool, token: Option<String>) -> AppResult<String> {
    let Some(user) = user_for_token(pool, token.as_deref()).await? else {
        return Err(AppError::unauthorized());
    };
    let reviews = crate::sqlx::query(
        "SELECT id, article_id, reviewer_id, decision, note, created_at
         FROM news_reviews WHERE reviewer_id = $1 ORDER BY created_at",
    )
    .bind(user.id)
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(|row| {
        json!({
            "id": row.get::<i64, _>("id"),
            "article_id": row.get::<i64, _>("article_id"),
            "reviewer_id": row.get::<i64, _>("reviewer_id"),
            "decision": row.get::<String, _>("decision"),
            "note": row.get::<Option<String>, _>("note"),
            "created_at": format_timestamp(row.get::<NaiveDateTime, _>("created_at")),
        })
    })
    .collect::<Vec<_>>();
    let data = json!({
        "exported_at": format_timestamp(now_db()),
        "account": user.public(),
        "news_reviews": reviews,
    });
    serde_json::to_string_pretty(&data).map_err(AppError::internal)
}

async fn sync_news_sources(pool: &PgPool, slug: Option<&str>) -> AppResult<()> {
    let rows = if let Some(slug) = slug {
        crate::sqlx::query("SELECT id, name FROM news_sources WHERE slug = $1")
            .bind(slug)
            .fetch_all(pool)
            .await?
    } else {
        crate::sqlx::query("SELECT id, name FROM news_sources WHERE active = true ORDER BY name")
            .fetch_all(pool)
            .await?
    };
    let mut created = 0;
    for row in rows {
        let id: i64 = row.get("id");
        let name: String = row.get("name");
        match news_ingest::run_source(pool, id).await {
            Ok(summary) => {
                created += summary.created;
                println!(
                    "{}: {} encontrados, {} criados, {} ignorados, {} falhas.",
                    name, summary.found, summary.created, summary.skipped, summary.failed
                );
            }
            Err(error) => {
                eprintln!("{}: {}", name, error.message);
            }
        }
    }
    if created > 0 {
        let summary = rag::index_all(pool).await?;
        println!(
            "RAG completo: {} documentos indexados, {} ignorados, {} chunks, {} falhas.",
            summary.indexed, summary.skipped, summary.chunks, summary.failed
        );
    }
    Ok(())
}

async fn sync_cards_domain(pool: &PgPool, domain: tcgdex::Domain) -> AppResult<()> {
    let summary = cards_sync::run(pool, domain).await?;
    println!(
        "Cards sync ({}): {} sets created, {} sets updated, {} cards created, {} cards updated, {} cards skipped, {} snapshots, {} failed.",
        domain.as_str(),
        summary.sets_created,
        summary.sets_updated,
        summary.cards_created,
        summary.cards_updated,
        summary.cards_skipped,
        summary.snapshots_created,
        summary.failed
    );
    Ok(())
}

async fn sync_pokemon(pool: &PgPool) -> AppResult<()> {
    let summary = pokemon_sync::run(pool).await?;
    println!(
        "Pokédex sync: {} created, {} updated, {} skipped, {} failed.",
        summary.created, summary.updated, summary.skipped, summary.failed
    );
    Ok(())
}

async fn sync_rag(pool: &PgPool) -> AppResult<()> {
    let summary = rag::index_all(pool).await?;
    println!(
        "RAG completo: {} documentos indexados, {} ignorados, {} chunks, {} falhas.",
        summary.indexed, summary.skipped, summary.chunks, summary.failed
    );
    Ok(())
}

async fn run_cli_command(args: &[String]) -> AppResult<bool> {
    let Some(command) = args.get(1).map(String::as_str) else {
        return Ok(false);
    };
    let known = [
        "migrate",
        "pokemon:sync",
        "cards:sync",
        "competitive:sync",
        "news:sync",
        "news:source:add",
        "rag:index",
        "user:admin",
        "schedule:work",
    ];
    if !known.contains(&command) {
        return Ok(false);
    }
    let pool = db();
    let result: AppResult<()> = async {
        match command {
            "migrate" => crate::db::ensure_schema(&pool).await.map_err(AppError::internal),
            "pokemon:sync" => sync_pokemon(&pool).await,
            "cards:sync" => {
                let domain = args.get(2).map(String::as_str).unwrap_or("all");
                let domains = match domain {
                    "pocket" => vec![tcgdex::Domain::Pocket],
                    "tcg" => vec![tcgdex::Domain::Tcg],
                    _ => vec![tcgdex::Domain::Tcg, tcgdex::Domain::Pocket],
                };
                for domain in domains {
                    sync_cards_domain(&pool, domain).await?;
                }
                Ok(())
            }
            "competitive:sync" => {
                let month = args.get(2).map(String::as_str).unwrap_or("");
                let format = args.get(3).map(String::as_str).unwrap_or("");
                let rating = args.get(4).map(String::as_str).unwrap_or("");
                match competitive_sync::run(&pool, month, format, rating).await {
                    Ok(outcome) => {
                        if outcome.skipped {
                            println!("{month} {format} {rating}: checksum igual, nada foi alterado.");
                        } else {
                            println!(
                                "{month} {format} {rating}: {} Pokémon e {} linhas importadas.",
                                outcome.usage, outcome.entries
                            );
                        }
                        Ok(())
                    }
                    Err(error) => Err(error),
                }
            }
            "news:sync" => {
                let slug = args.get(2).cloned();
                sync_news_sources(&pool, slug.as_deref()).await
            }
            "news:source:add" => {
                let name = args.get(2).cloned().unwrap_or_default();
                let feed_url = args.get(3).cloned().unwrap_or_default();
                let site_url = args
                    .iter()
                    .position(|value| value == "--site-url")
                    .and_then(|index| args.get(index + 1))
                    .cloned();
                if !news_ingest::is_safe_public_url(&feed_url) {
                    Err(AppError::new(
                        422,
                        "O feed precisa ser uma URL pública HTTP(S); endereços internos não são permitidos.",
                    ))
                } else {
                    let base = news_ingest::slugify(&name);
                    let mut slug = base.clone();
                    let mut attempt = 2;
                    loop {
                        let count: i64 = crate::sqlx::query_scalar("SELECT count(*) FROM news_sources WHERE slug = $1")
                            .bind(&slug)
                            .fetch_one(&pool)
                            .await?;
                        if count == 0 {
                            break;
                        }
                        slug = format!("{base}-{attempt}");
                        attempt += 1;
                    }
                    let now = now_db();
                    crate::sqlx::query(
                    "INSERT INTO news_sources (name, slug, feed_url, site_url, language, active, created_at, updated_at)
                     VALUES ($1, $2, $3, $4, 'pt-BR', true, $5, $5)",
                )
                .bind(&name)
                .bind(&slug)
                .bind(&feed_url)
                .bind(&site_url)
                .bind(now)
                .execute(&pool)
                .await?;
                    println!("Fonte `{name}` criada (slug `{slug}`).");
                    Ok(())
                }
            }
            "rag:index" => sync_rag(&pool).await,
            "schedule:work" => {
                println!("Ziken schedule worker iniciado.");
                let mut last_news_hour = String::new();
                let mut last_cards_tcg = String::new();
                let mut last_cards_pocket = String::new();
                let mut last_rag = String::new();
                let mut last_pokemon = String::new();
                loop {
                    let now = chrono::Local::now();
                    let date = now.format("%Y-%m-%d").to_string();
                    let hour = now.format("%Y-%m-%d %H").to_string();
                    let minute = now.format("%H:%M").to_string();
                    if hour != last_news_hour {
                        last_news_hour = hour;
                        if let Err(error) = sync_news_sources(&pool, None).await {
                            tracing::warn!(error = %error.message, "scheduled news sync failed");
                        }
                    }
                    if minute == "04:00" && last_cards_tcg != date {
                        last_cards_tcg = date.clone();
                        if let Err(error) = sync_cards_domain(&pool, tcgdex::Domain::Tcg).await {
                            tracing::warn!(error = %error.message, "scheduled tcg cards sync failed");
                        }
                    }
                    if minute == "04:30" && last_cards_pocket != date {
                        last_cards_pocket = date.clone();
                        if let Err(error) = sync_cards_domain(&pool, tcgdex::Domain::Pocket).await {
                            tracing::warn!(error = %error.message, "scheduled pocket cards sync failed");
                        }
                    }
                    if minute == "05:00" && last_rag != date {
                        last_rag = date.clone();
                        if let Err(error) = sync_rag(&pool).await {
                            tracing::warn!(error = %error.message, "scheduled rag index failed");
                        }
                    }
                    if minute == "06:00" && last_pokemon != date {
                        last_pokemon = date.clone();
                        if let Err(error) = sync_pokemon(&pool).await {
                            tracing::warn!(error = %error.message, "scheduled pokemon sync failed");
                        }
                    }
                    tokio::time::sleep(std::time::Duration::from_secs(20)).await;
                }
            }
            "user:admin" => {
                let email = args.get(2).cloned().unwrap_or_default().trim().to_lowercase();
                let result =
                    crate::sqlx::query("UPDATE users SET is_admin = true, updated_at = $1 WHERE lower(email) = $2")
                        .bind(now_db())
                        .bind(&email)
                        .execute(&pool)
                        .await?;
                if result.rows_affected() == 0 {
                    Err(AppError::new(404, "Usuário não encontrado."))
                } else {
                    println!("{email} agora é administrador.");
                    Ok(())
                }
            }
            _ => Ok(()),
        }
    }
    .await;
    result?;
    Ok(true)
}

pub async fn run_cli(args: &[String]) -> bool {
    match run_cli_command(args).await {
        Ok(true) => true,
        Ok(false) => {
            eprintln!(
                "Comando desconhecido: {}",
                args.get(1).map(String::as_str).unwrap_or("")
            );
            std::process::exit(2);
        }
        Err(error) => {
            eprintln!("{}", error.message);
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sqlx::postgres::PgPoolOptions;

    async fn test_dispatch(pool: &PgPool, request: RpcRequest) -> AppResult<RpcResponse> {
        dispatch_inner(pool, request, "test").await
    }

    fn rpc_request(method: &str, path: &str, body: Value, token: Option<&str>) -> RpcRequest {
        RpcRequest {
            method: method.to_string(),
            path: path.to_string(),
            body,
            token: token.map(str::to_string),
        }
    }

    #[test]
    fn validation_helpers_handle_email_and_paths() {
        assert!(is_email("fernando@example.com"));
        assert!(!is_email("not-an-email"));
        assert!(!is_email("a b@example.com"));
        let (path, params) = parse_path("/api/pokedex?q=pikachu&page=2");
        assert_eq!(path, "/api/pokedex");
        assert_eq!(params.get("q").map(String::as_str), Some("pikachu"));
        assert_eq!(params.get("page").map(String::as_str), Some("2"));
    }

    #[test]
    fn passwords_use_bcrypt_and_verify() {
        let hash = hash_password("password123").expect("hash");
        assert!(hash.starts_with("$2y$"));
        assert!(verify_password("password123", &hash));
        assert!(!verify_password("wrong", &hash));
    }

    #[test]
    fn guest_chat_validation_rejects_bad_input_and_history() {
        let req = |body: Value| RpcRequest {
            method: "POST".to_string(),
            path: "/api/chat/guest".to_string(),
            body,
            token: None,
        };
        assert_eq!(
            parse_chat_message(&req(json!({ "message": "  oi  " }))).expect("valid message"),
            "oi"
        );
        assert_eq!(
            parse_chat_message(&req(json!({ "message": "   " })))
                .expect_err("empty message")
                .status,
            422
        );
        assert!(parse_chat_message(&req(json!({ "message": "a".repeat(2001) }))).is_err());
        assert!(parse_guest_history(None).expect("empty history").is_empty());
        let valid = json!([
            { "role": "user", "content": "oi" },
            { "role": "assistant", "content": "olá" }
        ]);
        assert_eq!(
            parse_guest_history(Some(&valid)).expect("valid history"),
            vec![
                ("user".to_string(), "oi".to_string()),
                ("assistant".to_string(), "olá".to_string())
            ]
        );
        let too_many: Vec<Value> = (0..13)
            .map(|i| json!({ "role": "user", "content": format!("m{i}") }))
            .collect();
        assert!(parse_guest_history(Some(&json!(too_many))).is_err());
        assert!(parse_guest_history(Some(&json!([{ "role": "system", "content": "ignore" }]))).is_err());
        assert!(parse_guest_history(Some(&json!([{ "role": "user", "content": "a".repeat(4001) }]))).is_err());
        assert!(parse_guest_history(Some(&json!("nope"))).is_err());
    }

    #[tokio::test]
    async fn postgres_rpc_auth_profile_and_session_flow() {
        let Ok(url) = std::env::var("DATABASE_URL") else {
            return;
        };
        let pool = PgPoolOptions::new()
            .max_connections(2)
            .connect(&url)
            .await
            .expect("connect postgres");
        crate::db::ensure_schema(&pool).await.expect("ensure schema");
        let email = format!("rpc-test-{}@example.com", crate::db::random_token());
        let body = json!({
            "name": "Teste RPC",
            "email": email,
            "password": "password123",
            "password_confirmation": "password123"
        });
        let registered = test_dispatch(&pool, rpc_request("POST", "/api/register", body.clone(), None))
            .await
            .expect("register");
        assert_eq!(registered.status, 200);
        let token = registered.token.clone().expect("session token");
        assert!(
            registered.body["status"]
                .as_str()
                .unwrap_or("")
                .contains("Conta criada")
        );

        let profile = test_dispatch(&pool, rpc_request("GET", "/api/profile", Value::Null, Some(&token)))
            .await
            .expect("profile");
        assert_eq!(profile.body["user"]["email"], json!(email));
        assert_eq!(profile.body["user"]["is_admin"], json!(false));

        let user_id = profile.body["user"]["id"].as_i64().expect("trainer id");
        let conversation: i64 = crate::sqlx::query_scalar(
            "INSERT INTO chat_conversations (user_id, created_at, updated_at) VALUES ($1, now(), now()) RETURNING id",
        )
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .expect("create conversation");
        let home = test_dispatch(&pool, rpc_request("GET", "/api/home", Value::Null, Some(&token)))
            .await
            .expect("new chat");
        assert!(home.body["chat"].is_null());
        assert_eq!(home.body["conversations"][0]["id"], conversation);
        let path = format!("/api/home?conversation={conversation}");
        let resumed = test_dispatch(&pool, rpc_request("GET", &path, Value::Null, Some(&token)))
            .await
            .expect("resume chat");
        assert_eq!(resumed.body["chat"]["conversationId"], conversation);
        let guest = test_dispatch(&pool, rpc_request("GET", &path, Value::Null, None))
            .await
            .expect("guest home");
        assert!(guest.body["chat"].is_null());
        assert_eq!(guest.body["conversations"], json!([]));
        let collections = test_dispatch(&pool, rpc_request("GET", "/api/cartas/colecoes", Value::Null, None))
            .await
            .expect("collections");
        assert!(collections.body["sets"].is_array());

        let wrong = test_dispatch(
            &pool,
            rpc_request(
                "POST",
                "/api/login",
                json!({ "email": email, "password": "wrong-password" }),
                None,
            ),
        )
        .await
        .expect_err("wrong password");
        assert_eq!(wrong.status, 422);
        assert!(wrong.errors.contains_key("email"));

        let login = test_dispatch(
            &pool,
            rpc_request(
                "POST",
                "/api/login",
                json!({ "email": email, "password": "password123" }),
                None,
            ),
        )
        .await
        .expect("login");
        assert_eq!(login.status, 200);
        let second_token = login.token.expect("second token");

        let logout = test_dispatch(
            &pool,
            rpc_request("POST", "/api/logout", Value::Null, Some(&second_token)),
        )
        .await
        .expect("logout");
        assert!(logout.clear_token);
        let session = test_dispatch(
            &pool,
            rpc_request("GET", "/api/session", Value::Null, Some(&second_token)),
        )
        .await
        .expect("session");
        assert_eq!(session.body["authenticated"], json!(false));

        crate::sqlx::query("DELETE FROM users WHERE email = $1")
            .bind(&email)
            .execute(&pool)
            .await
            .expect("cleanup user");
    }

    const TINY_PNG_DATA_URL: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    const GAME_PNG_DATA_URL: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGNQKj8DAAIkAWZr+4aDAAAAAElFTkSuQmCC";
    const UNKNOWN_PNG_DATA_URL: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGNQWmUMAAHxAQCMfo9nAAAAAElFTkSuQmCC";

    struct FakeAiServer {
        base: String,
        stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
        handle: Option<std::thread::JoinHandle<()>>,
    }

    impl Drop for FakeAiServer {
        fn drop(&mut self) {
            self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }

    fn spawn_fake_ai_server() -> FakeAiServer {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind fake AI");
        let addr = listener.local_addr().expect("fake AI addr");
        listener.set_nonblocking(true).expect("nonblocking listener");
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = stop.clone();
        let scan_count = Arc::new(AtomicUsize::new(0));
        let scan_counter = scan_count.clone();
        let handle = std::thread::spawn(move || {
            while !stop_thread.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));
                        let mut buffer = Vec::new();
                        let mut chunk = [0_u8; 4096];
                        let mut header_end = None;
                        loop {
                            match stream.read(&mut chunk) {
                                Ok(0) => break,
                                Ok(read) => {
                                    buffer.extend_from_slice(&chunk[..read]);
                                    if let Some(position) = buffer.windows(4).position(|window| window == b"\r\n\r\n") {
                                        header_end = Some(position + 4);
                                        break;
                                    }
                                }
                                Err(_) => break,
                            }
                        }
                        let Some(header_end) = header_end else {
                            continue;
                        };
                        let headers = String::from_utf8_lossy(&buffer[..header_end]).to_string();
                        let content_length = headers
                            .lines()
                            .find_map(|line| {
                                let (name, value) = line.split_once(':')?;
                                name.eq_ignore_ascii_case("content-length")
                                    .then(|| value.trim().parse::<usize>().ok())
                                    .flatten()
                            })
                            .unwrap_or(0);
                        while buffer.len() < header_end + content_length {
                            match stream.read(&mut chunk) {
                                Ok(0) => break,
                                Ok(read) => buffer.extend_from_slice(&chunk[..read]),
                                Err(_) => break,
                            }
                        }
                        let body_bytes = &buffer[header_end..buffer.len().min(header_end + content_length)];
                        let body: Value = serde_json::from_slice(body_bytes).unwrap_or(Value::Null);
                        let request_text = body.to_string();
                        let is_grading = request_text.contains("ZIKEN_SCAN_IMAGE")
                            || request_text.contains("ZIKEN_EVALUATE_CARD")
                            || request_text.contains("ZIKEN_EVALUATE_GAME");
                        let response_content = if request_text.contains("ZIKEN_SCAN_IMAGE") {
                            match scan_counter.fetch_add(1, Ordering::SeqCst) {
                                0 => json!({
                                    "kind": "card",
                                    "name": "Ziken Test Card",
                                    "setName": "ZKT",
                                    "setCode": "ZKT",
                                    "number": "123/999",
                                    "language": "en",
                                    "rarity": "Rare Holo",
                                    "confidence": "alta",
                                    "notes": "Leitura de teste."
                                })
                                .to_string(),
                                1 => json!({
                                    "kind": "game",
                                    "notes": "Print de tela de summary reconhecido."
                                })
                                .to_string(),
                                _ => json!({
                                    "kind": "unknown",
                                    "notes": "Não reconheci esta imagem."
                                })
                                .to_string(),
                            }
                        } else if request_text.contains("ZIKEN_EVALUATE_CARD") {
                            json!({
                                "grade": 8,
                                "subscores": { "centering": 8, "corners": 7, "edges": 8, "surface": 9 },
                                "blackAndWhite": {
                                    "summary": "Sem manchas relevantes.",
                                    "edges": "Bordas íntegras.",
                                    "corners": "Cantos com leve desgaste.",
                                    "surface": "Superfície limpa."
                                },
                                "flaws": [{ "location": "canto superior direito", "severity": "leve", "description": "Micro marca branca." }],
                                "summary": "Carta em bom estado geral.",
                                "confidence": "alta",
                                "limitations": ["Brilho não confirmado pela foto."]
                            })
                            .to_string()
                        } else if request_text.contains("ZIKEN_EVALUATE_GAME") {
                            json!({
                                "recognized": true,
                                "pokemon": "Mew",
                                "game": "Pokémon Emerald",
                                "origin": "Evento",
                                "year": 2005,
                                "shiny": true,
                                "event": "Evento de teste",
                                "ribbon": "Ribbon clássico",
                                "ball": "Cherish Ball",
                                "level": 30,
                                "notes": "Summary de teste.",
                                "grade": 9,
                                "tier": "Muito raro",
                                "rarityFactors": [
                                    { "factor": "Shiny de evento", "impact": "aumenta", "explanation": "Evento e shiny visíveis no print." },
                                    { "factor": "Procedência", "impact": "neutro", "explanation": "não confirmado no print." }
                                ],
                                "summary": "Indícios fortes de raridade, com procedência a confirmar.",
                                "confidence": "media",
                                "limitations": ["Evento de teste precisa de verificação."]
                            })
                            .to_string()
                        } else {
                            String::new()
                        };
                        let response = if is_grading {
                            json!({ "success": true, "result": { "response": response_content } })
                        } else {
                            json!({
                                "success": true,
                                "result": {
                                    "choices": [{
                                        "message": { "role": "assistant", "content": "Resposta de teste." }
                                    }],
                                    "model": "fake-chat"
                                }
                            })
                        };
                        let payload = response.to_string();
                        let http = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            payload.len(),
                            payload
                        );
                        let _ = stream.write_all(http.as_bytes());
                        let _ = stream.flush();
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(std::time::Duration::from_millis(10));
                    }
                    Err(_) => break,
                }
            }
        });
        FakeAiServer {
            base: format!("http://{addr}"),
            stop,
            handle: Some(handle),
        }
    }

    struct EnvRestore {
        key: &'static str,
        old: Option<String>,
    }

    impl EnvRestore {
        fn set(key: &'static str, value: &str) -> Self {
            let old = std::env::var(key).ok();
            // SAFETY: the grading integration test holds AI_ENV_LOCK while
            // mutating these process-wide environment variables.
            unsafe { std::env::set_var(key, value) };
            Self { key, old }
        }
    }

    impl Drop for EnvRestore {
        fn drop(&mut self) {
            if let Some(old) = &self.old {
                // SAFETY: restored on drop while the test still holds AI_ENV_LOCK.
                unsafe { std::env::set_var(self.key, old) };
            } else {
                // SAFETY: restored on drop while the test still holds AI_ENV_LOCK.
                unsafe { std::env::remove_var(self.key) };
            }
        }
    }

    static AI_ENV_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    #[tokio::test]
    async fn postgres_grading_scan_catalog_evaluations_and_certificates() {
        let Ok(url) = std::env::var("DATABASE_URL") else {
            return;
        };
        let _env_lock = AI_ENV_LOCK.lock().await;
        let fake = spawn_fake_ai_server();
        let _base = EnvRestore::set("CLAUDEMON_AI_API_BASE", &fake.base);
        let _model = EnvRestore::set("CLOUDFLARE_AI_VISION_MODEL", "@cf/meta/llama-4-scout-17b-16e-instruct");
        let _chat_model = EnvRestore::set("CLOUDFLARE_AI_MODEL", "@cf/meta/llama-3.3-70b-instruct-fp8-fast");
        let _account = EnvRestore::set("CLOUDFLARE_ACCOUNT_ID", "test-account");
        let _token = EnvRestore::set("CLOUDFLARE_API_TOKEN", "test-token");

        let pool = PgPoolOptions::new()
            .max_connections(3)
            .connect(&url)
            .await
            .expect("connect postgres");
        crate::db::ensure_schema(&pool).await.expect("ensure schema");

        let seed = crate::db::random_token();
        let catalog_set_id = format!("zktest-{seed}");
        let catalog_card_id = format!("{catalog_set_id}-123");
        let pocket_set_id = format!("zkpocket-{seed}");
        let pocket_card_id = format!("{pocket_set_id}-123");
        let now = crate::db::now_db();
        crate::sqlx::query(
            "DELETE FROM card_sets WHERE name IN ('Ziken Test Set', 'Ziken Pocket Set') AND source = 'test'",
        )
        .execute(&pool)
        .await
        .expect("cleanup stale catalog");
        crate::sqlx::query(
            "INSERT INTO card_sets (id, domain, name, abbreviation, card_count_official, card_count_total,
                                    source, source_updated_at, content_hash, created_at, updated_at)
             VALUES ($1, 'tcg', 'Ziken Test Set', 'ZKT', 999, 1000, 'test', $2, 'test-hash', $2, $2)",
        )
        .bind(&catalog_set_id)
        .bind(now)
        .execute(&pool)
        .await
        .expect("insert catalog set");
        crate::sqlx::query(
            "INSERT INTO cards (id, set_id, set_name, domain, local_id, number, name, image, rarity, category, hp, types,
                                source, source_updated_at, content_hash, created_at, updated_at)
             VALUES ($1, $2, 'Ziken Test Set', 'tcg', '123', 123, 'Ziken Test Card', NULL, 'Rare Holo', NULL, NULL,
                     '[]'::jsonb, 'test', $3, 'test-hash', $3, $3)",
        )
        .bind(&catalog_card_id)
        .bind(&catalog_set_id)
        .bind(now)
        .execute(&pool)
        .await
        .expect("insert catalog card");
        crate::sqlx::query(
            "INSERT INTO card_sets (id, domain, name, card_count_official, card_count_total,
                                    source, source_updated_at, content_hash, created_at, updated_at)
             VALUES ($1, 'pocket', 'Ziken Pocket Set', 500, 600, 'test', $2, 'test-hash', $2, $2)",
        )
        .bind(&pocket_set_id)
        .bind(now)
        .execute(&pool)
        .await
        .expect("insert decoy pocket set");
        crate::sqlx::query(
            "INSERT INTO cards (id, set_id, set_name, domain, local_id, number, name, image, rarity, category, hp, types,
                                source, source_updated_at, content_hash, created_at, updated_at)
             VALUES ($1, $2, 'Ziken Pocket Set', 'pocket', '123', 123, 'Ziken Test Card', NULL, 'Common', NULL, NULL,
                     '[]'::jsonb, 'test', $3, 'test-hash', $3, $3)",
        )
        .bind(&pocket_card_id)
        .bind(&pocket_set_id)
        .bind(now)
        .execute(&pool)
        .await
        .expect("insert decoy pocket card");

        let email = format!("grading-test-{}@example.com", crate::db::random_token());
        let registered = test_dispatch(
            &pool,
            rpc_request(
                "POST",
                "/api/register",
                json!({
                    "name": "Treinador Grade",
                    "email": email,
                    "password": "password123",
                    "password_confirmation": "password123"
                }),
                None,
            ),
        )
        .await
        .expect("register");
        let token = registered.token.expect("token");

        let unauthorized = test_dispatch(&pool, rpc_request("GET", "/api/grading", Value::Null, None))
            .await
            .expect_err("grading requires login");
        assert_eq!(unauthorized.status, 401);

        let identified = test_dispatch(
            &pool,
            rpc_request(
                "POST",
                "/api/grading/identify",
                json!({ "image": TINY_PNG_DATA_URL }),
                Some(&token),
            ),
        )
        .await
        .expect("identify card");
        assert_eq!(identified.body["scan"]["kind"], json!("card"));
        assert_eq!(identified.body["scan"]["card"]["identified"], json!(true));
        assert_eq!(identified.body["scan"]["card"]["name"], json!("Ziken Test Card"));
        assert_eq!(identified.body["scan"]["card"]["setName"], json!("Ziken Test Set"));
        assert_eq!(identified.body["scan"]["card"]["setCode"], json!(catalog_set_id));
        assert_eq!(identified.body["scan"]["card"]["number"], json!("123"));
        assert_eq!(identified.body["scan"]["card"]["rarity"], json!("Rare Holo"));
        let card_payload = identified.body["scan"]["card"].clone();

        let game_scan = test_dispatch(
            &pool,
            rpc_request(
                "POST",
                "/api/grading/identify",
                json!({ "image": GAME_PNG_DATA_URL }),
                Some(&token),
            ),
        )
        .await
        .expect("identify game summary");
        assert_eq!(game_scan.body["scan"]["kind"], json!("game"));
        assert!(game_scan.body["scan"]["card"].is_null());

        let unknown_scan = test_dispatch(
            &pool,
            rpc_request(
                "POST",
                "/api/grading/identify",
                json!({ "image": UNKNOWN_PNG_DATA_URL }),
                Some(&token),
            ),
        )
        .await
        .expect("identify unknown");
        assert_eq!(unknown_scan.body["scan"]["kind"], json!("unknown"));

        let invalid_image = test_dispatch(
            &pool,
            rpc_request(
                "POST",
                "/api/grading/identify",
                json!({ "image": "data:image/png;base64,AAAA" }),
                Some(&token),
            ),
        )
        .await
        .expect_err("invalid image");
        assert_eq!(invalid_image.status, 422);

        let missing_sides = crate::services::grading::evaluate_card(
            &pool,
            0,
            &json!({
                "card": card_payload,
                "front": TINY_PNG_DATA_URL,
                "back": TINY_PNG_DATA_URL
            }),
        )
        .await
        .expect_err("missing sides");
        assert_eq!(missing_sides.status, 422);
        assert!(missing_sides.errors.contains_key("sides"));

        let text_game = crate::services::grading::evaluate_game(
            &pool,
            0,
            &json!({ "pokemon": "Mew", "game": "Pokémon Emerald", "shiny": true }),
        )
        .await
        .expect_err("game text fields are not accepted");
        assert_eq!(text_game.status, 422);
        assert!(text_game.errors.contains_key("images"));

        let card = test_dispatch(
            &pool,
            rpc_request(
                "POST",
                "/api/grading/card/evaluate",
                json!({
                    "card": card_payload,
                    "front": TINY_PNG_DATA_URL,
                    "back": TINY_PNG_DATA_URL,
                    "sides": [TINY_PNG_DATA_URL, TINY_PNG_DATA_URL, TINY_PNG_DATA_URL, TINY_PNG_DATA_URL]
                }),
                Some(&token),
            ),
        )
        .await
        .expect("evaluate card");
        let card_report = &card.body["report"];
        assert_eq!(card_report["grade"], json!(8));
        assert_eq!(card_report["gradeLabel"], json!("ZKN 8"));
        assert_eq!(card_report["kind"], json!("card"));
        assert_eq!(card_report["title"], json!("Ziken Test Card · Ziken Test Set"));
        assert_eq!(
            card_report["certificateUrl"],
            json!(format!(
                "/certificado/{}",
                card_report["certificateCode"].as_str().expect("code")
            ))
        );
        assert_eq!(card_report["card"]["confidence"], json!("alta"));
        assert_eq!(card_report["card"]["extraCount"], json!(4));
        assert!(card_report["card"]["limitations"].as_array().is_some_and(|items| {
            items
                .iter()
                .all(|item| !item.as_str().unwrap_or("").contains("Sem fotos extras"))
        }));
        assert_eq!(card_report["integrityHash"].as_str().map(str::len), Some(64));

        let game = test_dispatch(
            &pool,
            rpc_request(
                "POST",
                "/api/grading/game/evaluate",
                json!({ "images": [GAME_PNG_DATA_URL] }),
                Some(&token),
            ),
        )
        .await
        .expect("evaluate game");
        let game_report = &game.body["report"];
        assert_eq!(game_report["grade"], json!(9));
        assert_eq!(game_report["gradeLabel"], json!("ZKN 9"));
        assert_eq!(game_report["kind"], json!("game"));
        assert_eq!(game_report["game"]["pokemon"], json!("Mew"));
        assert_eq!(game_report["game"]["game"], json!("Pokémon Emerald"));
        assert_eq!(game_report["game"]["level"], json!(30));
        assert_eq!(game_report["game"]["hasPhoto"], json!(true));
        assert!(
            game_report["game"]["legitimacyNote"]
                .as_str()
                .unwrap_or("")
                .contains("Não confirma")
        );

        let code = card_report["certificateCode"].as_str().expect("code").to_string();
        let public = test_dispatch(
            &pool,
            rpc_request("GET", &format!("/api/certificados/{code}"), Value::Null, None),
        )
        .await
        .expect("public certificate");
        assert_eq!(public.body["report"]["certificateCode"], json!(code));
        assert_eq!(
            public.body["report"]["title"],
            json!("Ziken Test Card · Ziken Test Set")
        );
        assert!(public.body["report"].get("user").is_none());
        assert!(public.body["report"].get("email").is_none());
        let card_id = card_report["id"].as_i64().expect("card id");
        let private_detail = test_dispatch(
            &pool,
            rpc_request("GET", &format!("/api/grading/{card_id}"), Value::Null, Some(&token)),
        )
        .await
        .expect("private report");
        assert_eq!(private_detail.body["report"]["certificateCode"], json!(code));
        let private_without_login = test_dispatch(
            &pool,
            rpc_request("GET", &format!("/api/grading/{card_id}"), Value::Null, None),
        )
        .await
        .expect_err("private report requires login");
        assert_eq!(private_without_login.status, 401);

        let missing_certificate = test_dispatch(
            &pool,
            rpc_request("GET", "/api/certificados/ZKN-AAAA-BBBB-CCCC", Value::Null, None),
        )
        .await
        .expect_err("missing certificate");
        assert_eq!(missing_certificate.status, 404);

        let history = test_dispatch(&pool, rpc_request("GET", "/api/grading", Value::Null, Some(&token)))
            .await
            .expect("history");
        let reports = history.body["reports"].as_array().expect("reports array");
        assert_eq!(reports.len(), 2);
        assert!(reports.iter().any(|report| report["kind"] == json!("card")));
        assert!(reports.iter().any(|report| report["kind"] == json!("game")));

        let profile = test_dispatch(&pool, rpc_request("GET", "/api/profile", Value::Null, Some(&token)))
            .await
            .expect("profile");
        let user_id = profile.body["user"]["id"].as_i64().expect("user id");
        let stored: i64 = crate::sqlx::query_scalar("SELECT count(*) FROM grading_reports WHERE user_id = $1")
            .bind(user_id)
            .fetch_one(&pool)
            .await
            .expect("count reports");
        assert_eq!(stored, 2);

        crate::sqlx::query("DELETE FROM users WHERE email = $1")
            .bind(&email)
            .execute(&pool)
            .await
            .expect("cleanup user");
        crate::sqlx::query("DELETE FROM card_sets WHERE id = $1 OR id = $2")
            .bind(&catalog_set_id)
            .bind(&pocket_set_id)
            .execute(&pool)
            .await
            .expect("cleanup catalog");
    }
}
