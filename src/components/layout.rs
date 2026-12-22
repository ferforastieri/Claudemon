use dioxus::prelude::*;

use crate::api;
use crate::components::chrome::{FAN_NOTICE, LEGAL_LINKS};
use crate::components::icons::*;
use crate::types::{ChatView, HomeData};
use crate::{AppState, Route};

const NAV_ITEMS: [(&str, &str); 8] = [
    ("/", "Início"),
    ("/pokedex", "Pokédex"),
    ("/cartas", "Cartas & preços"),
    ("/noticias", "Notícias"),
    ("/competitivo", "Competitivo"),
    ("/times", "Times"),
    ("/buscar", "Busca"),
    ("/perfil", "Conta"),
];

#[derive(Clone, Copy)]
pub struct PokedexLayoutContext {
    pub menu_open: Signal<bool>,
    pub menu_collapsed: Signal<bool>,
    pub open_sidebar: EventHandler<()>,
    pub close_sidebar: EventHandler<()>,
    pub collapse_sidebar: EventHandler<()>,
}

impl PokedexLayoutContext {
    pub fn menu_expanded(&self) -> bool {
        (self.menu_open)() || !(self.menu_collapsed)()
    }
}

pub fn use_pokedex_layout() -> PokedexLayoutContext {
    use_context::<PokedexLayoutContext>()
}

#[component]
fn LensUnit(#[props(default)] small: bool) -> Element {
    let class = if small {
        "dex-lens-unit dex-lens-unit-small"
    } else {
        "dex-lens-unit"
    };
    rsx! {
        span { class, aria_hidden: "true",
            span { class: "dex-lens-unit-rim",
                span { class: "dex-lens-unit-glass",
                    span { class: "dex-lens-unit-glint" }
                }
            }
        }
    }
}

#[component]
fn SpeakerUnit(slots: usize, #[props(default)] class: String) -> Element {
    let class_name = format!("dex-speaker-unit {class}");
    rsx! {
        span { class: class_name, aria_hidden: "true",
            for index in 0..slots {
                span { key: "{index}" }
            }
        }
    }
}

#[component]
fn DPadUnit() -> Element {
    rsx! {
        span { class: "dex-dpad-unit", aria_hidden: "true",
            span { class: "dex-dpad-unit-arm dex-dpad-unit-up" }
            span { class: "dex-dpad-unit-arm dex-dpad-unit-right" }
            span { class: "dex-dpad-unit-arm dex-dpad-unit-down" }
            span { class: "dex-dpad-unit-arm dex-dpad-unit-left" }
            span { class: "dex-dpad-unit-center" }
        }
    }
}

#[component]
fn EdgeDeck() -> Element {
    rsx! {
        div { class: "dex-edge-deck", aria_hidden: "true",
            p { class: "dex-edge-deck-brand",
                span { "HOENN" }
                strong { "POKéDEX" }
            }
            div { class: "dex-edge-deck-row",
                DPadUnit {}
                span { class: "dex-edge-deck-ab",
                    span { class: "dex-edge-button dex-edge-button-b", "B" }
                    span { class: "dex-edge-button dex-edge-button-a", "A" }
                }
                span { class: "dex-edge-deck-pills",
                    span { "START" }
                    span { "SELECT" }
                }
                SpeakerUnit { slots: 4, class: "dex-speaker-unit-deck" }
            }
        }
    }
}

fn truncate_chars(value: &str, max: usize) -> String {
    let mut result = String::new();
    for ch in value.chars() {
        if result.chars().count() >= max {
            result.push('…');
            break;
        }
        result.push(ch);
    }
    result
}

fn conversation_title(chat: &Option<ChatView>) -> String {
    let Some(chat) = chat else {
        return "Conversa atual".to_string();
    };
    let Some(first) = chat.messages.iter().find(|message| message.role == "user") else {
        return "Conversa atual".to_string();
    };
    let text = first.content.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() > 46 {
        truncate_chars(&text, 46)
    } else {
        text
    }
}

fn conversation_time(chat: &Option<ChatView>) -> String {
    let Some(last) = chat.as_ref().and_then(|chat| chat.messages.last()) else {
        return String::new();
    };
    let Some(created) = last.created_at.as_deref() else {
        return String::new();
    };
    if created.len() >= 10 {
        let date = &created[..10];
        let mut parts = date.split('-');
        let year = parts.next().unwrap_or("");
        let month = parts.next().unwrap_or("");
        let day = parts.next().unwrap_or("");
        if !year.is_empty() && !month.is_empty() && !day.is_empty() {
            return format!("{day}/{month}");
        }
    }
    String::new()
}

#[component]
fn NavIcon(href: String) -> Element {
    match href.as_str() {
        "/pokedex" => rsx! { DexIcon { class: "dex-menu-icon" } },
        "/cartas" => rsx! { CardsIcon { class: "dex-menu-icon" } },
        "/noticias" => rsx! { NewsIcon { class: "dex-menu-icon" } },
        "/competitivo" => rsx! { ChartIcon { class: "dex-menu-icon" } },
        "/times" => rsx! { TeamIcon { class: "dex-menu-icon" } },
        "/buscar" => rsx! { SearchIcon { class: "dex-menu-icon" } },
        "/perfil" => rsx! { AccountIcon { class: "dex-menu-icon" } },
        _ => rsx! { ChatIcon { class: "dex-menu-icon" } },
    }
}

#[component]
fn PokedexSidebar(
    variant: String,
    active: String,
    chat: Option<ChatView>,
    authenticated: bool,
    on_close: EventHandler<()>,
    on_collapse: EventHandler<()>,
) -> Element {
    let navigator = use_navigator();
    let mut query = use_signal(String::new);
    let count = chat.as_ref().map(|chat| chat.messages.len()).unwrap_or(0);
    let time = conversation_time(&chat);
    let title = conversation_title(&chat);
    let inner_class = if variant == "nav" {
        "dex-menu-inner dex-menu-inner-nav"
    } else {
        "dex-menu-inner"
    };

    let submit_search = move |event: FormEvent| {
        event.prevent_default();
        on_close.call(());
        let term = query().trim().to_string();
        navigator.push(if term.is_empty() {
            "/buscar".to_string()
        } else {
            format!("/buscar?q={}", urlencoding::encode(&term))
        });
    };

    rsx! {
        div { class: inner_class,
            div { class: "dex-menu-bar",
                span { class: "dex-menu-bar-label", "MENU" }
                span { class: "dex-menu-bar-led", aria_hidden: "true" }
                button {
                    r#type: "button",
                    class: "dex-icon-button dex-menu-collapse",
                    onclick: move |_| on_collapse.call(()),
                    aria_label: "Recolher menu",
                    ChevronIcon { class: "dex-flip-x" }
                }
                button {
                    r#type: "button",
                    class: "dex-icon-button dex-menu-close",
                    onclick: move |_| on_close.call(()),
                    aria_label: "Fechar menu",
                    CloseIcon {}
                }
            }

            Link {
                to: "/",
                class: "dex-menu-row dex-menu-new",
                onclick: move |_| on_close.call(()),
                span { class: "dex-menu-cursor", aria_hidden: "true",
                    ChevronIcon {}
                }
                PlusIcon { class: "dex-menu-icon" }
                span { "NOVO CHAT" }
            }

            form { class: "dex-menu-search", role: "search", onsubmit: submit_search,
                label { r#for: "dex-menu-search", "BUSCAR NO SITE" }
                div { class: "dex-menu-search-box",
                    SearchIcon {}
                    input {
                        id: "dex-menu-search",
                        value: "{query}",
                        placeholder: "pikachu, carta, notícia…",
                        autocomplete: "off",
                        oninput: move |event| query.set(event.value()),
                    }
                    button { r#type: "submit", "IR" }
                }
            }

            div { class: "dex-menu-block",
                p { class: "dex-menu-label", "CONVERSAS" }
                if chat.is_some() {
                    {{
                        let is_current = active == "/";
                        let row_class = if is_current {
                            "dex-menu-row dex-history-row is-current"
                        } else {
                            "dex-menu-row dex-history-row"
                        };
                        rsx! {
                            Link {
                                to: "/",
                                class: row_class,
                                aria_current: is_current.then_some("page"),
                                onclick: move |_| on_close.call(()),
                                span { class: "dex-menu-cursor", aria_hidden: "true",
                                    ChevronIcon {}
                                }
                                ChatIcon { class: "dex-menu-icon" }
                                span { class: "dex-history-body",
                                    span { class: "dex-history-title", {title.clone()} }
                                    span { class: "dex-history-meta",
                                        "{count} "
                                        if count == 1 { "mensagem" } else { "mensagens" }
                                        if !time.is_empty() { " · {time}" }
                                    }
                                }
                            }
                        }
                    }}
                } else {
                    p { class: "dex-history-empty dex-history-empty-row",
                        if authenticated {
                            "Nenhuma conversa ainda."
                        } else {
                            "Entre para guardar suas conversas."
                        }
                    }
                }
            }

            nav { class: "dex-menu-block dex-menu-nav", aria_label: "Navegação principal",
                p { class: "dex-menu-label", "IR PARA" }
                for (href, label) in NAV_ITEMS.into_iter().filter(|(href, _)| *href != "/") {
                    {
                        let is_current = active == href;
                        let row_class = if is_current {
                            "dex-menu-row is-current"
                        } else {
                            "dex-menu-row"
                        };
                        rsx! {
                            Link {
                                key: "{href}",
                                to: href,
                                class: row_class,
                                aria_current: is_current.then_some("page"),
                                onclick: move |_| on_close.call(()),
                                span { class: "dex-menu-cursor", aria_hidden: "true",
                                    ChevronIcon {}
                                }
                                NavIcon { href: href.to_string() }
                                span { {label} }
                            }
                        }
                    }
                }
            }

            div { class: "dex-menu-legal",
                p { {FAN_NOTICE} }
                nav { aria_label: "Links legais", class: "dex-menu-legal-links",
                    for (href, label) in LEGAL_LINKS {
                        Link { key: "{href}", to: href, onclick: move |_| on_close.call(()), {label} }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AppLayout() -> Element {
    let route = use_route::<Route>();
    let active = active_section(&route);
    let variant = if active == "/competitivo" { "nav" } else { "dex" };

    let mut menu_open = use_signal(|| false);
    let mut menu_collapsed = use_signal(|| false);
    let mut chat_state = use_signal(|| None::<ChatView>);
    let mut authenticated = use_signal(|| false);

    use_resource(move || async move {
        if let Ok(data) = api::get::<HomeData>("/api/home").await {
            chat_state.set(data.chat);
            authenticated.set(data.authenticated);
        }
    });

    let open_sidebar = EventHandler::new(move |_| {
        let next = !(menu_collapsed)();
        menu_open.set(next);
        menu_collapsed.set(next);
    });
    let close_sidebar = EventHandler::new(move |_| {
        menu_open.set(false);
        menu_collapsed.set(false);
    });
    let collapse_sidebar = EventHandler::new(move |_| {
        menu_open.set(false);
        menu_collapsed.set(true);
    });

    let layout = PokedexLayoutContext {
        menu_open,
        menu_collapsed,
        open_sidebar,
        close_sidebar,
        collapse_sidebar,
    };
    use_context_provider(|| layout);

    let root_class = format!(
        "dex-root dex-edge {}{}",
        if variant == "nav" { "dex-nav " } else { "" },
        if (menu_collapsed)() { "is-menu-collapsed" } else { "" }
    );
    let layout_class = format!(
        "dex-layout {}{}",
        if (menu_collapsed)() { "is-collapsed " } else { "" },
        if (menu_open)() { "is-open" } else { "" }
    );

    rsx! {
        div { class: root_class,
            a { class: "dex-skip", href: "#dex-main", "Pular para o conteúdo" }

            div { class: "dex-stage",
                div { class: "dex-device",
                    div { class: "dex-chassis",
                        div { class: "dex-edge-ribbon", aria_hidden: "true",
                            LensUnit { small: true }
                            span { class: "dex-edge-ribbon-led" }
                            span { class: "dex-edge-ribbon-brand",
                                span { "HOENN" }
                                strong { "POKéDEX" }
                            }
                            SpeakerUnit { slots: 5, class: "dex-speaker-unit-ribbon" }
                            span { class: "dex-edge-ribbon-hinge",
                                span {}
                                span {}
                            }
                        }

                        div { class: "dex-bezel",
                            div { class: "dex-screen",
                                div { class: layout_class,
                                    aside {
                                        id: "dex-menu",
                                        class: "dex-menu",
                                        aria_label: "Menu principal",
                                        PokedexSidebar {
                                            variant: variant.to_string(),
                                            active: active.to_string(),
                                            chat: (chat_state)(),
                                            authenticated: (authenticated)(),
                                            on_close: close_sidebar,
                                            on_collapse: collapse_sidebar,
                                        }
                                        EdgeDeck {}
                                    }

                                    if (menu_open)() {
                                        button {
                                            r#type: "button",
                                            class: "dex-scrim",
                                            aria_label: "Fechar menu",
                                            onclick: move |_| close_sidebar.call(()),
                                        }
                                    }

                                    div { id: "dex-main", class: "dex-main", tabindex: "-1",
                                        Outlet::<Route> {}
                                    }
                                }
                                span { class: "dex-screen-glare", aria_hidden: "true" }
                            }
                        }

                        div { class: "dex-hardware", aria_hidden: "true",
                            span { class: "dex-hardware-lens",
                                LensUnit {}
                                span { class: "dex-hardware-led" }
                            }
                            span { class: "dex-hardware-hinge",
                                span { class: "dex-hardware-hinge-barrel" }
                                span { class: "dex-hardware-hinge-barrel" }
                            }
                            span { class: "dex-screw dex-screw-tl" }
                            span { class: "dex-screw dex-screw-tr" }
                            span { class: "dex-screw dex-screw-bl" }
                            span { class: "dex-screw dex-screw-br" }
                        }
                    }
                }
            }
        }
    }
}

pub fn active_section(route: &Route) -> &'static str {
    match route {
        Route::Home {} => "/",
        Route::PokedexIndex { .. } | Route::PokedexShow { .. } => "/pokedex",
        Route::CardsIndex { .. } | Route::CardsShow { .. } => "/cartas",
        Route::NewsIndex { .. } | Route::NewsShow { .. } => "/noticias",
        Route::CompetitiveIndex { .. } | Route::CompetitiveShow { .. } => "/competitivo",
        Route::TeamsIndex {}
        | Route::TeamNew {}
        | Route::TeamEdit { .. }
        | Route::TeamShow { .. }
        | Route::TeamAnalysis { .. }
        | Route::PublicTeam { .. } => "/times",
        Route::SearchIndex { .. } => "/buscar",
        Route::Login {}
        | Route::Register {}
        | Route::ForgotPassword {}
        | Route::ResetPassword { .. }
        | Route::VerifyEmail {}
        | Route::Profile {} => "/perfil",
        _ => "",
    }
}

pub fn use_app_state() -> AppState {
    use_context::<AppState>()
}
