use std::collections::BTreeMap;

use dioxus::prelude::*;
use serde_json::json;

use crate::api;
use crate::components::layout::use_app_state;
use crate::components::{AuthPanel, ErrorState, FormField, PageSkeleton, StatusBanner};
use crate::types::{MutationResponse, ResetPasswordData};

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
                    navigator.push(response.redirect.unwrap_or_else(|| "/perfil".to_string()));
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
        document::Title { "Entrar · Claudemon" }
        AuthPanel {
            title: "Acesse sua ficha".to_string(),
            subtitle: Some("Use o e-mail e a senha cadastrados para continuar o histórico, os times e a conversa com o Claudemon.".to_string()),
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
                    Link { class: "link text-sm", to: "/forgot-password", "Esqueci a senha" }
                }
                button { class: "btn btn-primary w-full", r#type: "submit", disabled: processing(),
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
                    navigator.push(response.redirect.unwrap_or_else(|| "/perfil".to_string()));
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
        document::Title { "Criar conta · Claudemon" }
        AuthPanel {
            title: "Abra sua ficha".to_string(),
            subtitle: Some("Depois do cadastro, enviamos um link para confirmar seu e-mail. A conta guarda o chat, os times e o histórico.".to_string()),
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
                button { class: "btn btn-primary w-full", r#type: "submit", disabled: processing(),
                    if processing() { "Criando conta..." } else { "Criar conta" }
                }
            }
        }
    }
}

#[component]
pub fn ForgotPassword() -> Element {
    let mut email = use_signal(String::new);
    let mut errors = use_signal(BTreeMap::<String, String>::new);
    let mut status = use_signal(|| None::<String>);
    let mut processing = use_signal(|| false);

    let submit = move |event: FormEvent| {
        event.prevent_default();
        if processing() {
            return;
        }
        processing.set(true);
        errors.set(BTreeMap::new());
        status.set(None);
        let body = json!({ "email": email() });
        spawn(async move {
            match api::post::<MutationResponse, _>("/api/forgot-password", &body).await {
                Ok(response) => status.set(response.status),
                Err(failure) => {
                    if !failure.errors.is_empty() {
                        errors.set(failure.errors.into_iter().collect());
                    }
                    if !failure.message.is_empty() {
                        status.set(Some(failure.message));
                    }
                }
            }
            processing.set(false);
        });
    };

    rsx! {
        document::Title { "Recuperar senha · Claudemon" }
        AuthPanel {
            title: "Esqueceu a senha?".to_string(),
            subtitle: Some("Informe seu e-mail. Se houver uma conta, enviaremos um link para redefinir a senha.".to_string()),
            footer: rsx! {
                Link { class: "link font-semibold", to: "/login", "Voltar para o login" }
            },
            StatusBanner { message: status() }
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
                button { class: "btn btn-primary w-full", r#type: "submit", disabled: processing(),
                    if processing() { "Enviando..." } else { "Enviar link" }
                }
            }
        }
    }
}

#[component]
pub fn ResetPassword(token: String, #[props(default)] email: Option<String>) -> Element {
    let email_value = email.unwrap_or_default();
    let token_key = token.clone();
    let email_key = email_value.clone();
    let resource = use_resource(use_reactive!(|(token_key, email_key)| async move {
        let encoded_token = urlencoding::encode(&token_key);
        let path = format!(
            "/api/reset-password/{encoded_token}?{}",
            api::query_string(&[("email", &email_key)])
        );
        api::get::<ResetPasswordData>(&path).await
    }));
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Redefinir senha · Claudemon" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Redefinir senha · Claudemon" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: "Não foi possível validar o link".to_string(),
                description: Some(error.message),
            }
        },
        Some(Ok(data)) => {
            if !data.valid {
                return rsx! {
                    document::Title { "Link inválido · Claudemon" }
                    AuthPanel {
                        title: "Link inválido ou expirado".to_string(),
                        subtitle: Some("Este link de redefinição não é mais válido. Peça um novo link para continuar.".to_string()),
                        footer: rsx! {
                            Link { class: "link font-semibold", to: "/forgot-password", "Pedir novo link" }
                        },
                        p { class: "text-sm leading-6 text-ink-soft",
                            "Por segurança, cada link pode ser usado uma única vez e expira em 60 minutos."
                        }
                    }
                };
            }
            rsx! {
                ResetPasswordForm { token: data.token, email: data.email }
            }
        }
    }
}

#[component]
fn ResetPasswordForm(token: String, email: String) -> Element {
    let mut state = use_app_state();
    let navigator = use_navigator();
    let token = use_signal(|| token);
    let mut email = use_signal(|| email);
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
            "token": token(),
            "email": email(),
            "password": password(),
            "password_confirmation": confirmation(),
        });
        spawn(async move {
            match api::post::<MutationResponse, _>("/api/reset-password", &body).await {
                Ok(response) => {
                    if let Some(status) = response.status {
                        state.flash.set(Some(status));
                    }
                    navigator.push(response.redirect.unwrap_or_else(|| "/login".to_string()));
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
        document::Title { "Definir nova senha · Claudemon" }
        AuthPanel {
            title: "Defina uma nova senha".to_string(),
            subtitle: Some("Escolha uma senha forte e confirme para concluir.".to_string()),
            footer: rsx! {
                Link { class: "link font-semibold", to: "/login", "Voltar para o login" }
            },
            StatusBanner { message: (!message().is_empty()).then_some(message()) }
            form { class: "space-y-4", onsubmit: submit,
                FormField {
                    label: "E-mail".to_string(),
                    name: "email".to_string(),
                    input_type: "email".to_string(),
                    autocomplete: "username".to_string(),
                    value: "{email}",
                    readonly: true,
                    error: errors().get("email").cloned(),
                    oninput: move |value| email.set(value),
                }
                FormField {
                    label: "Nova senha".to_string(),
                    name: "password".to_string(),
                    input_type: "password".to_string(),
                    autocomplete: "new-password".to_string(),
                    value: "{password}",
                    error: errors().get("password").cloned(),
                    required: true,
                    oninput: move |value| password.set(value),
                }
                FormField {
                    label: "Confirmar nova senha".to_string(),
                    name: "password_confirmation".to_string(),
                    input_type: "password".to_string(),
                    autocomplete: "new-password".to_string(),
                    value: "{confirmation}",
                    error: errors().get("password_confirmation").cloned(),
                    required: true,
                    oninput: move |value| confirmation.set(value),
                }
                button { class: "btn btn-primary w-full", r#type: "submit", disabled: processing(),
                    if processing() { "Salvando..." } else { "Redefinir senha" }
                }
            }
        }
    }
}

#[component]
pub fn VerifyEmail() -> Element {
    let state = use_app_state();
    let navigator = use_navigator();
    let mut status = use_signal(|| None::<String>);
    let mut processing = use_signal(|| false);
    let user = (state.user)();
    let some_email = user.as_ref().map(|user| user.email.clone()).unwrap_or_default();

    let resend = move |_| {
        if processing() {
            return;
        }
        processing.set(true);
        status.set(None);
        spawn(async move {
            match api::post_empty::<MutationResponse>("/api/verify-email").await {
                Ok(response) => {
                    if let Some(redirect) = response.redirect {
                        navigator.push(redirect);
                    } else {
                        status.set(
                            response
                                .status
                                .or_else(|| Some("Enviamos um novo link de verificação.".to_string())),
                        );
                    }
                }
                Err(failure) => status.set(Some(failure.message)),
            }
            processing.set(false);
        });
    };

    let logout = move |_| {
        spawn(async move {
            let _ = api::post_empty::<MutationResponse>("/api/logout").await;
            let _ = api::refresh_session(state).await;
            navigator.push("/login");
        });
    };

    rsx! {
        document::Title { "Verificação de e-mail · Claudemon" }
        AuthPanel {
            title: "Confirme seu e-mail".to_string(),
            subtitle: Some(format!("Enviamos um link de verificação para {some_email}. Abra o link para confirmar a conta.")),
            footer: rsx! { Link { class: "link font-semibold", to: "/perfil", "Ir para a ficha do treinador" } },
            StatusBanner { message: status() }
            div { class: "flex flex-col gap-3",
                button { class: "btn btn-primary w-full", r#type: "button", disabled: processing(), onclick: resend,
                    if processing() { "Enviando..." } else { "Reenviar link de verificação" }
                }
                button { class: "btn w-full", r#type: "button", onclick: logout, "Sair da conta" }
            }
        }
    }
}

#[component]
pub fn VerifyEmailLink(id: String, hash: String, expires: Option<String>, signature: Option<String>) -> Element {
    let resource = use_resource(use_reactive!(|(id, hash, expires, signature)| async move {
        let encoded_id = urlencoding::encode(&id);
        let encoded_hash = urlencoding::encode(&hash);
        let query = api::query_string(&[
            ("expires", expires.as_deref().unwrap_or("")),
            ("signature", signature.as_deref().unwrap_or("")),
        ]);
        let path = if query.is_empty() {
            format!("/api/verify-email/{encoded_id}/{encoded_hash}")
        } else {
            format!("/api/verify-email/{encoded_id}/{encoded_hash}?{query}")
        };
        api::get::<MutationResponse>(&path).await
    }));
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Verificação de e-mail · Claudemon" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Verificação de e-mail · Claudemon" }
            AuthPanel {
                title: "Link inválido ou expirado".to_string(),
                subtitle: Some("Esse link de verificação expirou ou já não corresponde ao seu e-mail. Peça um novo link.".to_string()),
                footer: rsx! {
                    Link { class: "link font-semibold", to: "/verify-email", "Pedir novo link" }
                },
                p { class: "text-sm leading-6 text-ink-soft", {error.message.clone()} }
            }
        },
        Some(Ok(response)) => rsx! {
            document::Title { "Verificação de e-mail · Claudemon" }
            AuthPanel {
                title: "E-mail confirmado".to_string(),
                subtitle: Some("Sua conta está verificada. Você já pode usar todos os recursos do Claudemon.".to_string()),
                footer: rsx! {
                    Link { class: "link font-semibold", to: "/perfil", "Ir para a ficha do treinador" }
                },
                StatusBanner { message: response.status.or_else(|| Some("E-mail confirmado.".to_string())) }
            }
        },
    }
}
