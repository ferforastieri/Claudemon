use dioxus::prelude::*;
use serde_json::json;

use crate::api;
use crate::components::icons::{ChevronIcon, MenuIcon};
use crate::components::layout::use_pokedex_layout;
use crate::components::sprite::brand_pixel;
use crate::types::{ChatMessageView, ChatResponse, ChatView, Citation};

const SUGGESTIONS: [&str; 3] = [
    "Qual o preço do Charizard base set?",
    "Quais são os tipos do Gengar?",
    "Como montar um time em volta do Blaziken?",
];

const GREETING: &str = "Saudações! Sou o Claudemon, seu guia Pokémon. Consulto a Pokédex, cartas, preços e o meta competitivo, sempre com a fonte.";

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
                    {part.clone()}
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

#[component]
fn AssistantRow(message: ChatMessageView, is_last: bool) -> Element {
    let citations = message.citations.clone().unwrap_or_default();
    let portrait = brand_pixel(257);
    rsx! {
        article { class: "dex-msg dex-msg-assistant",
            span { class: "dex-portrait", aria_hidden: "true",
                img { src: "{portrait}", alt: "", width: "96", height: "96" }
            }
            div { class: "dex-msg-body",
                p { class: "dex-nameplate",
                    span { "CLAUDEMON" }
                    span { class: "dex-nameplate-sub", "ASSISTENTE" }
                }
                div { class: "dex-dialogue",
                    MessageText { text: message.content.clone() }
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
                    "CLAUDEMON ESTÁ CONSULTANDO"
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
fn GuestInvite(notice: String) -> Element {
    let portrait = brand_pixel(255);
    rsx! {
        div { class: "dex-guest",
            div { class: "dex-guest-head",
                span { class: "dex-portrait dex-portrait-small", aria_hidden: "true",
                    img { src: "{portrait}", alt: "", width: "96", height: "96" }
                }
                div {
                    p { class: "dex-guest-label", "RASCUNHO SALVO" }
                    p { class: "dex-guest-title", "Sua mensagem está guardada." }
                }
            }
            p { class: "dex-guest-quote", "“{notice}”" }
            p { class: "dex-guest-help",
                "Entre ou crie uma conta para enviar ao Claudemon e guardar a resposta no histórico."
            }
            div { class: "dex-guest-actions",
                Link { to: "/login", class: "dex-menu-option",
                    span { class: "dex-option-cursor", aria_hidden: "true", ChevronIcon {} }
                    "ENTRAR"
                }
                Link { to: "/register", class: "dex-menu-option",
                    span { class: "dex-option-cursor", aria_hidden: "true", ChevronIcon {} }
                    "CRIAR CONTA"
                }
            }
        }
    }
}

#[component]
fn EmptyState(authenticated: bool, choose: EventHandler<String>) -> Element {
    let portrait = brand_pixel(255);
    rsx! {
        div { class: "dex-empty",
            div { class: "dex-empty-main",
                div { class: "dex-empty-dialogue",
                    span { class: "dex-portrait", aria_hidden: "true",
                        img { src: "{portrait}", alt: "", width: "96", height: "96" }
                    }
                    div { class: "dex-empty-copy",
                        p { class: "dex-empty-speaker", "CLAUDEMON" }
                        h2 { "Como posso ajudar?" }
                        p { {GREETING} }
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
                        "Você pode escrever à vontade. Para enviar e guardar a conversa, entre ou crie uma conta."
                    }
                }
            }

            figure { class: "dex-specimen",
                figcaption { class: "dex-specimen-head", "FICHA Nº 255" }
                img { src: "{portrait}", alt: "Torchic, o Pokémon inicial do Claudemon", width: "96", height: "96" }
                div { class: "dex-specimen-name", "TORCHIC" }
                div { class: "dex-specimen-meta",
                    span { class: "dex-type dex-type-fire", "FOGO" }
                    span { class: "dex-specimen-no", "Nº 255" }
                }
            }
        }
    }
}

#[component]
fn ChatHeader(count: usize) -> Element {
    let layout = use_pokedex_layout();
    let expanded = layout.menu_expanded();
    rsx! {
        header { class: "dex-chat-head",
            button {
                r#type: "button",
                class: "dex-header-menu",
                onclick: move |_| layout.open_sidebar.call(()),
                aria_controls: "dex-menu",
                aria_expanded: if expanded { "true" } else { "false" },
                aria_label: "Abrir menu",
                MenuIcon {}
                span { "MENU" }
            }
            div { class: "dex-chat-title",
                h1 { class: "dex-title-plaque", "CLAUDEMON" }
                p { class: "dex-chat-kicker", "ASSISTENTE POKéMON · CONVERSA" }
            }
            div { class: "dex-chat-meta",
                span { class: "dex-led", aria_hidden: "true" }
                span { "CONVERSA ATIVA" }
                span { class: "dex-chat-count", {format!("{count:02} MSG")} }
            }
        }
    }
}

#[component]
pub fn PokedexChat(chat: Option<ChatView>, authenticated: bool) -> Element {
    let mut chat_state = use_signal(|| chat);
    let mut input = use_signal(String::new);
    let mut processing = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut last_message = use_signal(String::new);
    let mut guest_notice = use_signal(|| None::<String>);
    let mut generation = use_signal(|| 0_u64);
    let messages = chat_state
        .read()
        .as_ref()
        .map(|view| view.messages.clone())
        .unwrap_or_default();
    let has_messages = !messages.is_empty();

    let mut send = move |text: String| {
        let message = text.trim().to_string();
        if message.is_empty() || processing() {
            return;
        }
        if !authenticated {
            guest_notice.set(Some(message));
            input.set(String::new());
            return;
        }
        last_message.set(message.clone());
        guest_notice.set(None);
        input.set(message.clone());
        error.set(None);
        processing.set(true);
        let current_generation = generation() + 1;
        generation.set(current_generation);
        spawn(async move {
            let result = api::post::<ChatResponse, _>("/api/chat", &json!({ "message": message })).await;
            if generation() != current_generation {
                return;
            }
            match result {
                Ok(response) => {
                    if let Some(updated) = response.chat {
                        chat_state.set(Some(updated));
                    } else if let Ok(shown) = api::get::<ChatResponse>("/api/chat").await {
                        chat_state.set(shown.chat);
                    }
                    input.set(String::new());
                }
                Err(failure) => {
                    error.set(Some(failure.message));
                    if let Ok(shown) = api::get::<ChatResponse>("/api/chat").await {
                        chat_state.set(shown.chat);
                    }
                }
            }
            if generation() == current_generation {
                processing.set(false);
            }
        });
    };

    let submit = move |event: FormEvent| {
        event.prevent_default();
        send(input());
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
        guest_notice.set(None);
    });

    rsx! {
        div { class: "dex-chat",
            ChatHeader { count: messages.len() }

            div { class: "dex-thread", role: "log", aria_live: "polite", aria_relevant: "additions", aria_label: "Mensagens da conversa", tabindex: "0",
                div { class: "dex-thread-inner",
                    if !has_messages && guest_notice().is_none() {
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

                    if let Some(notice) = guest_notice() {
                        GuestInvite { notice }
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
                if has_messages {
                    div { class: "dex-quick-questions", aria_label: "Perguntas sugeridas",
                        for suggestion in SUGGESTIONS {
                            button {
                                key: "{suggestion}",
                                r#type: "button",
                                onclick: move |_| choose.call(suggestion.to_string()),
                                ChevronIcon { class: "dex-quick-cursor" }
                                {suggestion}
                            }
                        }
                    }
                }

                form { onsubmit: submit,
                    label { r#for: "dex-chat-input", class: "dex-composer-label", "MENSAGEM" }
                    div { class: if processing() { "dex-composer-box is-busy" } else { "dex-composer-box" },
                        input {
                            id: "dex-chat-input",
                            value: "{input}",
                            placeholder: "Digite sua pergunta…",
                            maxlength: "2000",
                            disabled: processing(),
                            autocomplete: "off",
                            oninput: move |event| input.set(event.value()),
                        }
                        span { class: "dex-composer-caret", aria_hidden: "true" }
                        if processing() {
                            button {
                                r#type: "button",
                                class: "dex-submit dex-submit-cancel",
                                onclick: cancel,
                                span { class: "dex-button-face dex-button-b", "B" }
                                span { "CANCELAR" }
                            }
                        } else {
                            button {
                                r#type: "submit",
                                class: "dex-submit",
                                disabled: input().trim().is_empty(),
                                aria_label: "Enviar mensagem",
                                span { class: "dex-button-face dex-button-a", "A" }
                                span { "ENVIAR" }
                            }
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
