use std::collections::BTreeMap;

use dioxus::prelude::*;
use serde_json::json;

use crate::api;
use crate::components::layout::use_app_state;
use crate::components::{AuthPanel, ErrorState, FormField, PageSkeleton, StatusBanner};
use crate::types::{MutationResponse, ProfileData, User};

#[component]
pub fn Profile() -> Element {
    let navigator = use_navigator();
    let mut revision = use_signal(|| 0_u32);
    let resource = use_resource(use_reactive!(|(revision)| async move {
        let _ = revision;
        api::get::<ProfileData>("/api/profile").await
    }));
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Perfil · Claudemon" }
            PageSkeleton {}
        },
        Some(Err(error)) if error.is_unauthorized() => rsx! {
            document::Title { "Perfil · Claudemon" }
            ErrorState { title: "Entre para acessar o perfil".to_string(), description: Some("Faça login para gerenciar seus dados.".to_string()) }
        },
        Some(Err(error)) => rsx! {
            document::Title { "Perfil · Claudemon" }
            ErrorState { status: (error.status != 0).then_some(error.status), title: "Não foi possível carregar o perfil".to_string(), description: Some(error.message) }
        },
        Some(Ok(data)) => {
            let user = data.user;
            rsx! {
                ProfileForm {
                    key: "{user.id}",
                    user,
                    on_saved: move |_| { revision += 1; },
                    on_deleted: move |_| { navigator.push("/"); },
                }
            }
        }
    }
}

#[component]
fn ProfileForm(user: User, on_saved: EventHandler<()>, on_deleted: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let navigator = use_navigator();

    let mut name = use_signal(|| user.name.clone());
    let mut email = use_signal(|| user.email.clone());
    let mut profile_password = use_signal(String::new);
    let mut profile_errors = use_signal(BTreeMap::<String, String>::new);
    let mut profile_message = use_signal(String::new);
    let mut profile_processing = use_signal(|| false);

    let mut current_password = use_signal(String::new);
    let mut new_password = use_signal(String::new);
    let mut confirmation = use_signal(String::new);
    let mut password_errors = use_signal(BTreeMap::<String, String>::new);
    let mut password_message = use_signal(String::new);
    let mut password_processing = use_signal(|| false);

    let mut delete_password = use_signal(String::new);
    let mut delete_confirmation = use_signal(String::new);
    let mut delete_errors = use_signal(BTreeMap::<String, String>::new);
    let mut delete_message = use_signal(String::new);
    let mut delete_processing = use_signal(|| false);

    let update_profile = move |event: FormEvent| {
        event.prevent_default();
        if profile_processing() {
            return;
        }
        profile_processing.set(true);
        profile_errors.set(BTreeMap::new());
        profile_message.set(String::new());
        let body = json!({
            "name": name(),
            "email": email(),
            "profile_current_password": profile_password(),
        });
        spawn(async move {
            match api::post::<MutationResponse, _>("/api/profile", &body).await {
                Ok(response) => {
                    profile_password.set(String::new());
                    profile_message.set(response.status.unwrap_or_else(|| "Perfil atualizado.".to_string()));
                    let _ = api::refresh_session(state).await;
                    on_saved.call(());
                }
                Err(failure) => {
                    if !failure.errors.is_empty() {
                        profile_errors.set(failure.errors.into_iter().collect());
                    }
                    if !failure.message.is_empty() {
                        profile_message.set(failure.message);
                    }
                }
            }
            profile_processing.set(false);
        });
    };

    let update_password = move |event: FormEvent| {
        event.prevent_default();
        if password_processing() {
            return;
        }
        password_processing.set(true);
        password_errors.set(BTreeMap::new());
        password_message.set(String::new());
        let body = json!({
            "current_password": current_password(),
            "password": new_password(),
            "password_confirmation": confirmation(),
        });
        spawn(async move {
            match api::post::<MutationResponse, _>("/api/profile/password", &body).await {
                Ok(response) => {
                    current_password.set(String::new());
                    new_password.set(String::new());
                    confirmation.set(String::new());
                    password_message.set(response.status.unwrap_or_else(|| "Senha atualizada.".to_string()));
                }
                Err(failure) => {
                    if !failure.errors.is_empty() {
                        password_errors.set(failure.errors.into_iter().collect());
                    }
                    if !failure.message.is_empty() {
                        password_message.set(failure.message);
                    }
                }
            }
            password_processing.set(false);
        });
    };

    let delete_account = move |event: FormEvent| {
        event.prevent_default();
        if delete_processing() {
            return;
        }
        delete_processing.set(true);
        delete_errors.set(BTreeMap::new());
        delete_message.set(String::new());
        let body = json!({
            "password": delete_password(),
            "confirmation": delete_confirmation(),
        });
        spawn(async move {
            match api::post::<MutationResponse, _>("/api/account/delete", &body).await {
                Ok(response) => {
                    if let Some(status) = response.status {
                        state.flash.set(Some(status));
                    }
                    let _ = api::refresh_session(state).await;
                    navigator.push(response.redirect.unwrap_or_else(|| "/".to_string()));
                    on_deleted.call(());
                }
                Err(failure) => {
                    if !failure.errors.is_empty() {
                        delete_errors.set(failure.errors.into_iter().collect());
                    }
                    if !failure.message.is_empty() {
                        delete_message.set(failure.message);
                    }
                }
            }
            delete_processing.set(false);
        });
    };

    let logout = move |_| {
        spawn(async move {
            let _ = api::post_empty::<MutationResponse>("/api/logout").await;
            let _ = api::refresh_session(state).await;
            navigator.push("/");
        });
    };

    let export_url = api::absolute_url("/api/account/export");

    rsx! {
        document::Title { "Perfil · Claudemon" }
        AuthPanel {
            title: format!("Ficha de {}", user.name),
            subtitle: Some("Gerencie os dados de acesso e a segurança da conta.".to_string()),
            footer: rsx! {
                button { class: "link font-semibold text-margin disabled:opacity-60", r#type: "button", onclick: logout, "Sair da conta" }
            },

            StatusBanner { message: (state.flash)() }

            if user.is_admin {
                p { class: "note mb-5",
                    "Você é administrador. "
                    Link { class: "link font-semibold", to: "/admin/noticias", "Abrir moderação de notícias" }
                }
            }
            if user.email_verified_at.is_some() {
                p { class: "note mb-5", "E-mail confirmado." }
            } else {
                p { class: "note mb-5 border-torchic",
                    "Seu e-mail ainda não foi confirmado. "
                    Link { class: "link font-semibold", to: "/verify-email", "Confirmar agora" }
                }
            }

            section {
                h2 { class: "dex-section-title", "Dados do treinador" }
                StatusBanner { message: (!profile_message().is_empty()).then_some(profile_message()) }
                form { class: "mt-3 space-y-4", onsubmit: update_profile,
                    FormField {
                        label: "Nome".to_string(),
                        name: "name".to_string(),
                        autocomplete: "name".to_string(),
                        value: "{name}",
                        error: profile_errors().get("name").cloned(),
                        required: true,
                        oninput: move |value| name.set(value),
                    }
                    FormField {
                        label: "E-mail".to_string(),
                        name: "email".to_string(),
                        input_type: "email".to_string(),
                        autocomplete: "email".to_string(),
                        value: "{email}",
                        error: profile_errors().get("email").cloned(),
                        required: true,
                        oninput: move |value| email.set(value),
                    }
                    FormField {
                        label: "Senha atual".to_string(),
                        name: "profile_current_password".to_string(),
                        input_type: "password".to_string(),
                        autocomplete: "current-password".to_string(),
                        value: "{profile_password}",
                        hint: Some("Confirme sua senha para alterar nome ou e-mail.".to_string()),
                        error: profile_errors().get("profile_current_password").cloned(),
                        required: true,
                        oninput: move |value| profile_password.set(value),
                    }
                    button { class: "btn btn-primary w-full", r#type: "submit", disabled: profile_processing(),
                        if profile_processing() { "Salvando..." } else { "Salvar ficha" }
                    }
                }
            }

            section { class: "mt-7 border-t-2 border-ink pt-5",
                h2 { class: "dex-section-title", "Alterar senha" }
                StatusBanner { message: (!password_message().is_empty()).then_some(password_message()) }
                form { class: "mt-3 space-y-4", onsubmit: update_password,
                    FormField {
                        label: "Senha atual".to_string(),
                        name: "current_password".to_string(),
                        input_type: "password".to_string(),
                        autocomplete: "current-password".to_string(),
                        value: "{current_password}",
                        error: password_errors().get("current_password").cloned(),
                        required: true,
                        oninput: move |value| current_password.set(value),
                    }
                    FormField {
                        label: "Nova senha".to_string(),
                        name: "password".to_string(),
                        input_type: "password".to_string(),
                        autocomplete: "new-password".to_string(),
                        value: "{new_password}",
                        error: password_errors().get("password").cloned(),
                        required: true,
                        oninput: move |value| new_password.set(value),
                    }
                    FormField {
                        label: "Confirmar nova senha".to_string(),
                        name: "password_confirmation".to_string(),
                        input_type: "password".to_string(),
                        autocomplete: "new-password".to_string(),
                        value: "{confirmation}",
                        error: password_errors().get("password_confirmation").cloned(),
                        required: true,
                        oninput: move |value| confirmation.set(value),
                    }
                    button { class: "btn w-full", r#type: "submit", disabled: password_processing(),
                        if password_processing() { "Salvando..." } else { "Atualizar senha" }
                    }
                }
            }

            section { class: "mt-7 border-t-2 border-ink pt-5",
                h2 { class: "dex-section-title", "Privacidade e dados" }
                p { class: "mt-2 text-sm leading-6 text-ink-soft",
                    "Baixe uma cópia dos seus dados ou exclua a conta. A exclusão remove o acesso imediatamente e os backups podem permanecer por até 30 dias. Veja a "
                    Link { class: "link font-semibold", to: "/privacidade", "política de privacidade" }
                    "."
                }
                a { href: "{export_url}", class: "btn mt-3", "Baixar meus dados (JSON)" }

                StatusBanner { message: (!delete_message().is_empty()).then_some(delete_message()) }
                form { class: "note mt-5 border-margin/50 bg-margin/5", onsubmit: delete_account,
                    p { class: "dex-section-title dex-error", "Excluir conta" }
                    p { class: "mt-1 text-xs leading-5 text-ink-soft",
                        "Digite sua senha e a palavra EXCLUIR para confirmar. Esta ação não pode ser desfeita."
                    }
                    div { class: "mt-3 grid gap-3 sm:grid-cols-2",
                        FormField {
                            label: "Senha atual".to_string(),
                            name: "delete_password".to_string(),
                            input_type: "password".to_string(),
                            autocomplete: "current-password".to_string(),
                            value: "{delete_password}",
                            error: delete_errors().get("password").cloned(),
                            required: true,
                            oninput: move |value| delete_password.set(value),
                        }
                        FormField {
                            label: "Confirmação".to_string(),
                            name: "delete_confirmation".to_string(),
                            placeholder: "EXCLUIR".to_string(),
                            value: "{delete_confirmation}",
                            error: delete_errors().get("confirmation").cloned(),
                            required: true,
                            oninput: move |value| delete_confirmation.set(value),
                        }
                    }
                    button { class: "btn btn-danger mt-3", r#type: "submit", disabled: delete_processing(),
                        if delete_processing() { "Excluindo..." } else { "Excluir minha conta" }
                    }
                }
            }
        }
    }
}
