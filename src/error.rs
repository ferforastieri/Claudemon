use std::collections::BTreeMap;
use std::fmt;

use serde_json::{Value, json};

#[derive(Debug, Clone)]
pub struct AppError {
    pub status: u16,
    pub message: String,
    pub errors: BTreeMap<String, Vec<String>>,
}

pub type AppResult<T> = Result<T, AppError>;

impl AppError {
    pub fn new(status: u16, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
            errors: BTreeMap::new(),
        }
    }

    pub fn validation(errors: BTreeMap<String, Vec<String>>, message: impl Into<String>) -> Self {
        Self {
            status: 422,
            message: message.into(),
            errors,
        }
    }

    pub fn field(field: &str, message: impl Into<String>) -> Self {
        let mut errors = BTreeMap::new();
        errors.insert(field.to_string(), vec![message.into()]);
        Self::validation(errors, "Revise os campos destacados.")
    }

    pub fn internal(cause: impl fmt::Display) -> Self {
        tracing::error!(error = %cause, "dioxus backend error");
        Self::new(500, "Erro interno do servidor.")
    }

    pub fn unauthorized() -> Self {
        Self::new(401, "Entre na sua conta para continuar.")
    }

    pub fn not_found() -> Self {
        Self::new(404, "Não encontramos o recurso solicitado.")
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::new(403, message)
    }

    pub fn body(&self) -> Value {
        if self.errors.is_empty() {
            json!({ "message": self.message })
        } else {
            json!({ "message": self.message, "errors": self.errors })
        }
    }
}

impl From<crate::sqlx::Error> for AppError {
    fn from(error: crate::sqlx::Error) -> Self {
        Self::internal(error)
    }
}
