use dioxus::prelude::*;

use crate::components::chrome::LEGAL_LINKS;
use crate::components::icons::*;
use crate::safe_area::SafeAreaSignal;
use crate::{AppState, Route};

const NAV_ITEMS: [(&str, &str); 6] = [
    ("/", "Chat"),
    ("/avaliacao", "Avaliação"),
    ("/pokedex", "Pokédex"),
    ("/cartas", "Cartas"),
    ("/competitivo", "Competitivo"),
    ("/noticias", "Notícias"),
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
fn NavIcon(href: String) -> Element {
    let icon = match href.as_str() {
        "/pokedex" => asset!("/assets/brand/rotom-phone.png"),
        "/cartas" | "/avaliacao" => asset!("/assets/brand/blue-card.png"),
        "/competitivo" => asset!("/assets/brand/vs-seeker.png"),
        "/noticias" => asset!("/assets/brand/journal.png"),
        _ => asset!("/assets/brand/poke-ball.png"),
    };
    rsx! { img { src: icon, alt: "", class: "os-icon" } }
}

#[component]
pub fn AppLayout() -> Element {
    let route = use_route::<Route>();
    let active = active_section(&route);
    let state = use_app_state();
    let user = (state.user)();
    let authenticated = (state.authenticated)();

    let mut menu_open = use_signal(|| false);
    let mut menu_collapsed = use_signal(|| false);
    let open_sidebar = EventHandler::new(move |_| {
        menu_open.set(true);
        menu_collapsed.set(false);
    });
    let close_sidebar = EventHandler::new(move |_| {
        menu_open.set(false);
    });
    let toggle_sidebar = EventHandler::new(move |_| {
        if menu_open() {
            menu_open.set(false);
        } else {
            menu_open.set(true);
            menu_collapsed.set(false);
        }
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
    crate::keyboard::use_keyboard_reveal();

    let signed_in = authenticated || user.is_some();
    let root_style = (use_context::<SafeAreaSignal>())().css_variables();

    rsx! {
        div { class: "dex-root os-root", style: "{root_style}",
            a { class: "dex-skip", href: "#dex-main", "Pular para o conteúdo" }

            div { class: "os-shell",
                header { class: "os-header",
                    div { class: "os-header-inner",
                        Link { to: "/", class: "os-brand",
                            img { src: asset!("/assets/brand/ziken-tvcg.png"), alt: "Ziken TVCG", class: "os-logo" }
                        }
                        nav { class: "os-nav", aria_label: "Navegação principal",
                            for (href, label) in NAV_ITEMS {
                                {
                                    let is_current = active == href;
                                    let class = if is_current { "is-active" } else { "" };
                                    rsx! {
                                        Link {
                                            key: "{href}",
                                            to: href,
                                            class: "{class}",
                                            aria_current: is_current.then_some("page"),
                                            NavIcon { href: href.to_string() }
                                            span { {label} }
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "os-header-actions",
                            MobileNavToggle { open: menu_open, ontoggle: toggle_sidebar, onclose: close_sidebar }
                            if signed_in {
                                Link { to: "/perfil", class: "os-avatar-chip",
                                    "Minha conta"
                                }
                            } else {
                                Link { to: "/login", class: "os-link-btn", "Entrar" }
                            }
                        }
                    }
                    if (menu_open)() {
                        aside {
                            id: "os-sheet",
                            class: "os-sheet",
                            aria_label: "Menu principal",
                            onkeydown: move |event| {
                                if event.key() == Key::Named(NamedKey::Escape) {
                                    close_sidebar.call(());
                                }
                            },
                            nav { class: "os-sheet-nav", aria_label: "Navegação principal",
                                for (href, label) in NAV_ITEMS {
                                    {
                                        let is_current = active == href;
                                        let class = if is_current { "is-active" } else { "" };
                                        rsx! {
                                            Link {
                                                key: "{href}",
                                                to: href,
                                                class: "{class}",
                                                aria_current: is_current.then_some("page"),
                                                onclick: move |_| close_sidebar.call(()),
                                                NavIcon { href: href.to_string() }
                                                span { {label} }
                                            }
                                        }
                                    }
                                }
                            }
                            div { class: "os-sheet-actions",
                                if signed_in {
                                    Link { to: "/perfil", class: "os-primary-btn", onclick: move |_| close_sidebar.call(()), "Minha conta" }
                                } else {
                                    Link { to: "/login", class: "os-link-btn", onclick: move |_| close_sidebar.call(()), "Entrar" }
                                    Link { to: "/register", class: "os-primary-btn", onclick: move |_| close_sidebar.call(()), "Criar conta" }
                                }
                            }
                            div { class: "os-sheet-legal",
                                nav { aria_label: "Links legais",
                                    for (href, label) in LEGAL_LINKS {
                                        Link { key: "{href}", to: href, onclick: move |_| close_sidebar.call(()), {label} }
                                    }
                                }
                            }
                        }
                    }
                }

                if (menu_open)() {
                    button {
                        r#type: "button",
                        class: "os-sheet-scrim",
                        aria_label: "Fechar menu",
                        tabindex: "-1",
                        onclick: move |_| close_sidebar.call(()),
                    }
                }

                main { id: "dex-main", class: "os-main", tabindex: "-1",
                    Outlet::<Route> {}
                }

                footer { class: "os-footer",
                    div { class: "os-footer-inner",
                        Link { to: "/", class: "os-brand",
                            img { src: asset!("/assets/brand/ziken-tvcg.png"), alt: "Ziken TVCG", class: "os-footer-logo" }
                        }
                        nav { class: "os-footer-nav", aria_label: "Links legais",
                            for (href, label) in LEGAL_LINKS {
                                Link { key: "{href}", to: href, {label} }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Renders after mount so hydrated SSR pages (Dioxus 0.8 alpha) bind the click
/// listener on a client-created node instead of losing it during hydration.
#[component]
fn MobileNavToggle(open: Signal<bool>, ontoggle: EventHandler<()>, onclose: EventHandler<()>) -> Element {
    let mut mounted = use_signal(|| false);
    use_effect(move || mounted.set(true));

    if !(mounted)() {
        return rsx! { span { class: "os-toggle-slot", aria_hidden: "true" } };
    }

    let expanded = (open)();
    rsx! {
        button {
            r#type: "button",
            class: "os-mobile-toggle",
            onclick: move |_| ontoggle.call(()),
            onkeydown: move |event| {
                if (open)() && event.key() == Key::Named(NamedKey::Escape) {
                    onclose.call(());
                }
            },
            aria_controls: "os-sheet",
            aria_expanded: if expanded { "true" } else { "false" },
            aria_label: if expanded { "Fechar menu" } else { "Abrir menu" },
            MenuIcon {}
            span { "MENU" }
        }
    }
}

pub fn active_section(route: &Route) -> &'static str {
    match route {
        Route::Home { .. } => "/",
        Route::GradingPage {} | Route::CertificatePage { .. } => "/avaliacao",
        Route::PokedexIndex { .. } | Route::PokedexShow { .. } => "/pokedex",
        Route::CardsIndex { .. } | Route::CardsShow { .. } => "/cartas",
        Route::NewsIndex { .. } | Route::NewsShow { .. } => "/noticias",
        Route::CompetitiveIndex { .. } | Route::CompetitiveShow { .. } => "/competitivo",
        Route::TeamsIndex {}
        | Route::TeamNew {}
        | Route::TeamEdit { .. }
        | Route::TeamShow { .. }
        | Route::TeamAnalysis { .. }
        | Route::PublicTeam { .. } => "/competitivo",
        Route::Profile {} | Route::Login {} | Route::Register {} => "/perfil",
        _ => "",
    }
}

pub fn use_app_state() -> AppState {
    use_context::<AppState>()
}
