use std::collections::BTreeMap;

use dioxus::prelude::*;
use serde_json::json;

use crate::api;
use crate::components::layout::use_app_state;
use crate::components::{AuthPanel, Button, ButtonKind, FormField, StatusBanner};
use crate::types::MutationResponse;

#[component]
pub fn Login() -> Element {
    let state = use_app_state();
    let navigator = use_navigator();
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut remember = use_signal(|| false);
    let mut errors = use_signal(BTreeMap::<String, String>::new);
    let mut message = use_signal(String::new);
    let mut processing = use_signal(|| false);

    let submit = move |event: FormEvent| {
        event.prevent_default();
        if processing() {
            return;
        }
        processing.set(true);
        errors.set(BTreeMap::new());
        message.set(String::new());
        let body = json!({
            "email": email(),
            "password": password(),
            "remember": remember(),
        });
        spawn(async move {
            match api::post::<MutationResponse, _>("/api/login", &body).await {
                Ok(response) => {
                    let _ = api::refresh_session(state).await;
                    let redirect = if crate::grading_pending::has_pending_front() {
                        "/avaliacao".to_string()
                    } else {
                        response.redirect.unwrap_or_else(|| "/perfil".to_string())
                    };
                    navigator.push(redirect);
                }
                Err(failure) => {
                    if !failure.errors.is_empty() {
                        errors.set(failure.errors.into_iter().collect());
                    }
                    if !failure.message.is_empty() {
                        message.set(failure.message);
                    }
                }
            }
            processing.set(false);
        });
    };

    rsx! {
        document::Title { "Entrar · Ziken" }
        AuthPanel {
            title: "Acesse sua ficha".to_string(),
            subtitle: Some("Use o e-mail e a senha cadastrados para continuar o histórico, os times e a conversa com o Ziken.".to_string()),
            footer: rsx! {
                "Ainda não tem conta? "
                Link { class: "link font-semibold", to: "/register", "Criar conta" }
            },
            StatusBanner { message: (!message().is_empty()).then_some(message()) }
            form { class: "space-y-4", onsubmit: submit,
                FormField {
                    label: "E-mail".to_string(),
                    name: "email".to_string(),
                    input_type: "email".to_string(),
                    autocomplete: "email".to_string(),
                    value: "{email}",
                    error: errors().get("email").cloned(),
                    required: true,
                    oninput: move |value| email.set(value),
                }
                FormField {
                    label: "Senha".to_string(),
                    name: "password".to_string(),
                    input_type: "password".to_string(),
                    autocomplete: "current-password".to_string(),
                    value: "{password}",
                    error: errors().get("password").cloned(),
                    required: true,
                    oninput: move |value| password.set(value),
                }
                div { class: "flex flex-wrap items-center justify-between gap-3",
                    label { class: "flex items-center gap-2 text-sm text-ink-soft",
                        input {
                            r#type: "checkbox",
                            checked: remember(),
                            onchange: move |event| remember.set(event.checked()),
                            class: "h-4 w-4 accent-combusken",
                        }
                        "Lembrar de mim"
                    }
                }
                Button { kind: ButtonKind::Primary, button_type: "submit".to_string(), class: "w-full", disabled: processing(),
                    if processing() { "Entrando..." } else { "Entrar" }
                }
            }
        }
    }
}

#[component]
pub fn Register() -> Element {
    let mut state = use_app_state();
    let navigator = use_navigator();
    let mut name = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut confirmation = use_signal(String::new);
    let mut errors = use_signal(BTreeMap::<String, String>::new);
    let mut message = use_signal(String::new);
    let mut processing = use_signal(|| false);

    let submit = move |event: FormEvent| {
        event.prevent_default();
        if processing() {
            return;
        }
        processing.set(true);
        errors.set(BTreeMap::new());
        message.set(String::new());
        let body = json!({
            "name": name(),
            "email": email(),
            "password": password(),
            "password_confirmation": confirmation(),
        });
        spawn(async move {
            match api::post::<MutationResponse, _>("/api/register", &body).await {
                Ok(response) => {
                    if let Some(status) = response.status {
                        state.flash.set(Some(status));
                    }
                    let _ = api::refresh_session(state).await;
                    let redirect = if crate::grading_pending::has_pending_front() {
                        "/avaliacao".to_string()
                    } else {
                        response.redirect.unwrap_or_else(|| "/perfil".to_string())
                    };
                    navigator.push(redirect);
                }
                Err(failure) => {
                    if !failure.errors.is_empty() {
                        errors.set(failure.errors.into_iter().collect());
                    }
                    if !failure.message.is_empty() {
                        message.set(failure.message);
                    }
                }
            }
            processing.set(false);
        });
    };

    rsx! {
        document::Title { "Criar conta · Ziken" }
        AuthPanel {
            title: "Abra sua ficha".to_string(),
            subtitle: Some("A conta guarda o chat, os times e o histórico.".to_string()),
            footer: rsx! {
                "Já tem conta? "
                Link { class: "link font-semibold", to: "/login", "Entrar" }
            },
            if !message().is_empty() {
                p { class: "note mb-5 text-sm", {message()} }
            }
            form { class: "space-y-4", onsubmit: submit,
                FormField {
                    label: "Nome".to_string(),
                    name: "name".to_string(),
                    autocomplete: "name".to_string(),
                    value: "{name}",
                    error: errors().get("name").cloned(),
                    required: true,
                    oninput: move |value| name.set(value),
                }
                FormField {
                    label: "E-mail".to_string(),
                    name: "email".to_string(),
                    input_type: "email".to_string(),
                    autocomplete: "email".to_string(),
                    value: "{email}",
                    error: errors().get("email").cloned(),
                    required: true,
                    oninput: move |value| email.set(value),
                }
                FormField {
                    label: "Senha".to_string(),
                    name: "password".to_string(),
                    input_type: "password".to_string(),
                    autocomplete: "new-password".to_string(),
                    value: "{password}",
                    hint: Some("Mínimo de 8 caracteres.".to_string()),
                    error: errors().get("password").cloned(),
                    required: true,
                    oninput: move |value| password.set(value),
                }
                FormField {
                    label: "Confirmar senha".to_string(),
                    name: "password_confirmation".to_string(),
                    input_type: "password".to_string(),
                    autocomplete: "new-password".to_string(),
                    value: "{confirmation}",
                    error: errors().get("password_confirmation").cloned(),
                    required: true,
                    oninput: move |value| confirmation.set(value),
                }
                p { class: "text-xs leading-5 text-ink-soft",
                    "Ao criar a conta, você concorda com os "
                    Link { class: "link font-semibold", to: "/termos", "Termos de uso" }
                    " e a "
                    Link { class: "link font-semibold", to: "/privacidade", "Política de privacidade" }
                    "."
                }
                Button { kind: ButtonKind::Primary, button_type: "submit".to_string(), class: "w-full", disabled: processing(),
                    if processing() { "Criando conta..." } else { "Criar conta" }
                }
            }
        }
    }
}
