use dioxus::prelude::*;
use serde_json::json;

use crate::api;
use crate::components::controls::{Button, ButtonKind, Input};
use crate::components::grading::PhotoPicker;
use crate::components::icons::ChevronIcon;
use crate::components::sprite::brand_pixel;
use crate::types::{ChatMessageView, ChatResponse, ChatView, Citation, GuestChatResponse};

const SUGGESTIONS: [&str; 3] = [
    "Qual o preço do Charizard base set?",
    "Quais são os tipos do Gengar?",
    "Como montar um time em volta do Blaziken?",
];

const GREETING: &str = "O que você quer saber sobre Pokémon?";

#[component]
fn LinkedText(text: String) -> Element {
    let tokens: Vec<String> = text.split_inclusive(char::is_whitespace).map(str::to_string).collect();
    rsx! {
        for (index, token) in tokens.iter().enumerate() {
            {
                let trimmed = token.trim_end_matches(|c: char| c.is_whitespace() || matches!(c, '.' | ',' | ';' | ')' | ']'));
                let suffix = &token[trimmed.len()..];
                if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
                    rsx! {
                        a { key: "{index}", href: "{trimmed}", target: "_blank", rel: "noreferrer",
                            {trimmed}
                            {suffix}
                        }
                    }
                } else if trimmed.starts_with("/certificado/") {
                    rsx! {
                        Link { key: "{index}", to: trimmed.to_string(), class: "dex-inline-link",
                            {trimmed}
                            {suffix}
                        }
                    }
                } else {
                    rsx! { span { key: "{index}", {token.clone()} } }
                }
            }
        }
    }
}

#[component]
fn MessageText(text: String) -> Element {
    let parts: Vec<String> = text
        .split("**")
        .enumerate()
        .map(|(index, part)| {
            if index % 2 == 1 {
                format!("\u{1}{part}\u{1}")
            } else {
                part.to_string()
            }
        })
        .collect();
    rsx! {
        p { class: "dex-message-text",
            for (index, part) in parts.iter().enumerate() {
                if part.starts_with('\u{1}') && part.ends_with('\u{1}') && part.chars().count() >= 2 {
                    strong { key: "{index}", {&part[1..part.len() - 1]} }
                } else {
                    LinkedText { key: "{index}", text: part.clone() }
                }
            }
        }
    }
}

#[component]
fn Citations(citations: Vec<Citation>) -> Element {
    if citations.is_empty() {
        return rsx! {};
    }
    rsx! {
        aside { class: "dex-citations", aria_label: "Fontes da resposta",
            p { class: "dex-citations-title", "MAIS INFORMAÇÕES" }
            ol {
                for (index, citation) in citations.iter().enumerate() {
                    li { key: "{citation.label}-{index}",
                        span { class: "dex-citation-no", aria_hidden: "true",
                            {format!("{:02}", index + 1)}
                        }
                        span { class: "dex-citation-body",
                            if let Some(url) = citation.url.clone() {
                                a { href: "{url}", target: "_blank", rel: "noreferrer", {citation.label.clone()} }
                            } else {
                                span { {citation.label.clone()} }
                            }
                            span { class: "dex-citation-source",
                                {citation.source.clone()}
                                if let Some(retrieved) = citation.retrieved_at.clone() {
                                    " · {retrieved}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn cited_species(citations: &[Citation]) -> Option<String> {
    citations.iter().find_map(|citation| {
        let name = citation.url.as_deref()?.strip_prefix("/pokedex/")?;
        (!name.is_empty() && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')).then(|| name.to_string())
    })
}

#[component]
fn SpeciesPanel(name: String) -> Element {
    use crate::format::{stat_label, title_case, type_label};
    let data = use_resource(use_reactive!(|(name)| async move {
        api::get::<crate::types::PokemonDetail>(&format!("/api/resumo/{name}")).await
    }));
    let Some(Ok(mon)) = data.read().clone() else {
        return rsx! {};
    };
    let types = mon
        .types
        .iter()
        .map(|kind| type_label(kind))
        .collect::<Vec<_>>()
        .join("  /  ");
    rsx! {
        Link { class: "species-panel", to: format!("/pokedex/{}", mon.name),
            div {
                small { {format!("Pokédex nacional  /  Nº {:04}", mon.id)} }
                h2 { {title_case(&mon.name)} }
                b { "{types}" }
                div { class: "species-stats",
                    for stat in &mon.stats {
                        div { key: "{stat.name}", class: "dex-stat-row",
                            span { {stat_label(&stat.name)} }
                            span { class: "dex-stat-track", span { class: "dex-stat-bar", style: "width: {stat.value.min(150) * 100 / 150}%" } }
                            b { "{stat.value}" }
                        }
                    }
                }
            }
            img { src: "{mon.image}", alt: "{mon.name}" }
        }
    }
}

#[component]
fn AssistantRow(message: ChatMessageView, is_last: bool) -> Element {
    let citations = message.citations.clone().unwrap_or_default();
    let portrait = brand_pixel(255);
    let species = cited_species(&citations);
    rsx! {
        article { class: "dex-msg dex-msg-assistant",
            span { class: "dex-portrait", aria_hidden: "true",
                img { src: "{portrait}", alt: "", width: "96", height: "96" }
            }
            div { class: "dex-msg-body",
                p { class: "dex-nameplate",
                    span { "Ziken" }
                    span { class: "dex-nameplate-sub", "ASSISTENTE" }
                }
                div { class: "dex-dialogue",
                    MessageText { text: message.content.clone() }
                    if let Some(name) = species.filter(|_| is_last) { SpeciesPanel { name } }
                    Citations { citations }
                    if is_last {
                        p { class: "dex-dialogue-foot", "Respostas podem conter erros. Confira nas fontes." }
                    }
                }
            }
        }
    }
}

#[component]
fn UserRow(message: ChatMessageView) -> Element {
    rsx! {
        article { class: "dex-msg dex-msg-user",
            div { class: "dex-msg-body",
                p { class: "dex-nameplate dex-nameplate-user",
                    span { "VOCÊ" }
                }
                div { class: "dex-dialogue dex-dialogue-user",
                    MessageText { text: message.content.clone() }
                }
            }
        }
    }
}

#[component]
fn Typing() -> Element {
    let portrait = brand_pixel(256);
    rsx! {
        div { class: "dex-typing",
            span { class: "dex-portrait dex-portrait-small", aria_hidden: "true",
                img { src: "{portrait}", alt: "", width: "96", height: "96" }
            }
            div {
                p { class: "dex-typing-title",
                    "ZIKEN ESTÁ CONSULTANDO"
                    span { class: "dex-typing-dots", aria_hidden: "true",
                        span {}
                        span {}
                        span {}
                    }
                }
                p { class: "dex-typing-sub", "Pokédex, cartas, preços e meta competitivo." }
            }
        }
    }
}

#[component]
fn EmptyState(authenticated: bool, choose: EventHandler<String>) -> Element {
    let portrait = asset!("/assets/brand/255-artwork.png");
    rsx! {
        div { class: "dex-empty",
            div { class: "dex-empty-main",
                div { class: "dex-empty-dialogue",
                    span { class: "dex-portrait", aria_hidden: "true",
                        img { src: "{portrait}", alt: "", width: "96", height: "96" }
                    }
                    div { class: "dex-empty-copy",
                        h2 { {GREETING} }
                    }
                }

                div { class: "dex-suggestion-box",
                    p { class: "dex-suggestion-title", "PERGUNTAS" }
                    for suggestion in SUGGESTIONS {
                        button {
                            key: "{suggestion}",
                            r#type: "button",
                            class: "dex-menu-option",
                            onclick: move |_| choose.call(suggestion.to_string()),
                            span { class: "dex-option-cursor", aria_hidden: "true", ChevronIcon {} }
                            span { {suggestion} }
                        }
                    }
                }

                if !authenticated {
                    p { class: "dex-empty-help",
                        "Converse sem entrar. Crie uma conta se quiser guardar o histórico."
                    }
                }
            }

        }
    }
}

#[component]
pub fn PokedexChat(
    chat: Option<ChatView>,
    authenticated: bool,
    #[props(default)] conversation_id: Option<i64>,
) -> Element {
    let navigator = use_navigator();
    let mut chat_state = use_signal(|| chat);
    let mut guest_messages = use_signal(Vec::<ChatMessageView>::new);
    let mut input = use_signal(String::new);
    let mut processing = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut photo_error = use_signal(|| None::<String>);
    let mut last_message = use_signal(String::new);
    let mut generation = use_signal(|| 0_u64);
    crate::android_picker::use_photo_result(move |result| match result {
        Ok(image) => {
            photo_error.set(None);
            crate::grading_pending::set_pending_front(image);
            navigator.push("/avaliacao");
        }
        Err(message) => photo_error.set(Some(message)),
    });

    let messages = if authenticated {
        chat_state
            .read()
            .as_ref()
            .map(|view| view.messages.clone())
            .unwrap_or_default()
    } else {
        guest_messages.read().clone()
    };
    let has_messages = !messages.is_empty();

    let mut send = move |text: String| {
        let message = text.trim().to_string();
        if message.is_empty() || processing() {
            return;
        }
        last_message.set(message.clone());
        error.set(None);
        processing.set(true);
        let current_generation = generation() + 1;
        generation.set(current_generation);
        if authenticated {
            input.set(message.clone());
            spawn(async move {
                let result = api::post::<ChatResponse, _>(
                    "/api/chat",
                    &json!({ "message": message, "conversation_id": conversation_id }),
                )
                .await;
                if generation() != current_generation {
                    return;
                }
                match result {
                    Ok(response) => {
                        if let Some(updated) = response.chat {
                            if conversation_id.is_none() {
                                navigator.replace(crate::Route::Home {
                                    conversation: Some(updated.conversation_id),
                                });
                            }
                            chat_state.set(Some(updated));
                        }
                        input.set(String::new());
                    }
                    Err(failure) => {
                        error.set(Some(failure.message));
                    }
                }
                if generation() == current_generation {
                    processing.set(false);
                }
            });
        } else {
            let history: Vec<serde_json::Value> = guest_messages
                .read()
                .iter()
                .filter(|item| item.role == "user" || item.role == "assistant")
                .rev()
                .take(10)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .map(|item| json!({ "role": item.role, "content": item.content }))
                .collect();
            guest_messages.write().push(ChatMessageView {
                role: "user".to_string(),
                content: message.clone(),
                ..Default::default()
            });
            input.set(String::new());
            spawn(async move {
                let result = api::post::<GuestChatResponse, _>(
                    "/api/chat/guest",
                    &json!({ "message": message, "history": history }),
                )
                .await;
                if generation() != current_generation {
                    return;
                }
                match result {
                    Ok(response) => {
                        guest_messages.write().push(response.reply);
                    }
                    Err(failure) => {
                        {
                            let mut list = guest_messages.write();
                            if list
                                .last()
                                .is_some_and(|last| last.role == "user" && last.content == message)
                            {
                                list.pop();
                            }
                        }
                        input.set(message.clone());
                        error.set(Some(failure.message));
                    }
                }
                if generation() == current_generation {
                    processing.set(false);
                }
            });
        }
    };

    let submit = move |event: FormEvent| {
        event.prevent_default();
        send(input());
    };
    let send_from_button = move |_| send(input());
    let send_from_key = move |event: KeyboardEvent| {
        if event.key() == Key::Named(NamedKey::Enter)
            || matches!(&event.key(), Key::Character(text) if text == "\n" || text == "\r")
        {
            event.prevent_default();
            send(input());
        }
    };
    let retry = move |_| {
        let previous = last_message();
        send(previous);
    };
    let cancel = move |_| {
        generation.set(generation() + 1);
        processing.set(false);
        input.set(String::new());
    };
    let choose = EventHandler::new(move |text: String| {
        input.set(text);
    });

    rsx! {
        div { class: "dex-chat",
            h1 { class: "sr-only", "Chat com Ziken" }

            div { class: "dex-thread", role: "log", aria_live: "polite", aria_relevant: "additions", aria_label: "Mensagens da conversa", tabindex: "0",
                div { class: "dex-thread-inner",
                    if !has_messages {
                        EmptyState { authenticated, choose }
                    }

                    if has_messages {
                        div { class: "dex-thread-list",
                            for (index, message) in messages.iter().enumerate() {
                                if message.role == "assistant" {
                                    AssistantRow {
                                        key: "{message.role}-{index}",
                                        message: message.clone(),
                                        is_last: index + 1 == messages.len(),
                                    }
                                } else {
                                    UserRow { key: "{message.role}-{index}", message: message.clone() }
                                }
                            }
                        }
                    }

                    if processing() {
                        Typing {}
                    }

                    if let Some(message) = error() {
                        div { class: "dex-chat-error", role: "alert",
                            p { class: "dex-chat-error-title", "FALHA NA CONSULTA" }
                            p { {message} }
                            if !last_message().is_empty() {
                                button { r#type: "button", class: "dex-menu-option", onclick: retry,
                                    span { class: "dex-option-cursor", aria_hidden: "true", ChevronIcon {} }
                                    "TENTAR DE NOVO"
                                }
                            }
                        }
                    }
                }
            }

            div { class: "dex-composer",
                form { onsubmit: submit,
                    label { r#for: "dex-chat-input", class: "dex-composer-label", "MENSAGEM" }
                    div { class: if processing() { "dex-composer-box is-busy" } else { "dex-composer-box" },
                        img { class: "os-icon", src: asset!("/assets/brand/rotom-phone.png"), alt: "" }
                        if input().is_empty() {
                            span { class: "dex-composer-placeholder", aria_hidden: "true", "Digite sua pergunta…" }
                        }
                        Input {
                            id: "dex-chat-input".to_string(),
                            value: "{input}",
                            placeholder: "Digite sua pergunta…".to_string(),
                            maxlength: "2000".to_string(),
                            disabled: processing(),
                            autocomplete: "off".to_string(),
                            oninput: move |value| input.set(value),
                            onkeydown: send_from_key,
                        }
                        span { class: "dex-composer-caret", aria_hidden: "true" }
                        if processing() {
                            Button {
                                kind: ButtonKind::Secondary,
                                button_type: "button".to_string(),
                                class: "dex-submit dex-submit-cancel",
                                onclick: cancel,
                                span { class: "dex-button-face dex-button-b", "B" }
                                span { "Cancelar" }
                            }
                        } else {
                            Button {
                                kind: ButtonKind::Primary,
                                button_type: "button".to_string(),
                                class: "dex-submit",
                                disabled: input().trim().is_empty(),
                                aria_label: "Enviar mensagem".to_string(),
                                onclick: send_from_button,
                                span { class: "dex-button-face dex-button-a", "A" }
                                span { "Enviar" }
                            }
                        }
                    }
                    div { class: "dex-composer-tools",
                        PhotoPicker {
                            label: "Avaliar carta com foto".to_string(),
                            compact: true,
                            disabled: processing(),
                            on_pick: move |image| {
                                photo_error.set(None);
                                crate::grading_pending::set_pending_front(image);
                                navigator.push("/avaliacao");
                            },
                            on_error: move |message| photo_error.set(Some(message)),
                        }
                        if let Some(message) = photo_error() {
                            span { role: "alert", class: "dex-photo-error", {message} }
                        }
                    }
                    if let Some(message) = error() {
                        p { class: "dex-error", {message} }
                    }
                    p { class: "dex-composer-help", "ENTER ENVIA · RESPOSTAS PODEM CONTER ERROS." }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_requires_a_local_species_citation() {
        let source = |url: &str| Citation {
            url: Some(url.into()),
            ..Default::default()
        };
        assert_eq!(
            cited_species(&[source("https://example.org/pokedex/mew"), source("/pokedex/../perfil")]),
            None
        );
        assert_eq!(
            cited_species(&[source("/cartas/base1-4"), source("/pokedex/mr-mime")]).as_deref(),
            Some("mr-mime")
        );
    }
}
