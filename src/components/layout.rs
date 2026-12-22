use dioxus::prelude::*;

use crate::api;
use crate::components::chrome::{FAN_NOTICE, LEGAL_LINKS};
use crate::components::icons::*;
use crate::components::sprite::brand_pixel;
use crate::types::HomeData;
use crate::{AppState, Route};

const NAV_ITEMS: [(&str, &str); 5] = [
    ("/", "Chat"),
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
    match href.as_str() {
        "/pokedex" => rsx! { DexIcon {} },
        "/cartas" => rsx! { CardsIcon {} },
        "/competitivo" => rsx! { ChartIcon {} },
        "/noticias" => rsx! { NewsIcon {} },
        "/perfil" => rsx! { AccountIcon {} },
        _ => rsx! { ChatIcon {} },
    }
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
    let mut home_authenticated = use_signal(|| false);

    use_resource(move || async move {
        if let Ok(data) = api::get::<HomeData>("/api/home").await {
            home_authenticated.set(data.authenticated);
        }
    });

    let open_sidebar = EventHandler::new(move |_| {
        menu_open.set(true);
        menu_collapsed.set(false);
    });
    let close_sidebar = EventHandler::new(move |_| {
        menu_open.set(false);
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

    let signed_in = authenticated || (home_authenticated)() || user.is_some();
    let trainer_name = user
        .as_ref()
        .map(|value| value.name.clone())
        .unwrap_or_else(|| "Conta".to_string());

    rsx! {
        div { class: "dex-root os-root",
            a { class: "dex-skip", href: "#dex-main", "Pular para o conteúdo" }

            div { class: "os-shell",
                header { class: "os-header",
                    Link { to: "/", class: "os-brand",
                        BrandMark { class: "os-brand-mark" }
                        span { class: "os-brand-copy",
                            "Claudemon"
                            small { "Collector's OS" }
                        }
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
                        button {
                            r#type: "button",
                            class: "os-mobile-toggle",
                            onclick: move |_| open_sidebar.call(()),
                            aria_controls: "os-drawer",
                            aria_expanded: if (menu_open)() { "true" } else { "false" },
                            aria_label: "Abrir menu",
                            MenuIcon {}
                            span { "MENU" }
                        }
                        if signed_in {
                            Link { to: "/perfil", class: "os-avatar-chip",
                                img { src: brand_pixel(255), alt: "", width: "26", height: "26" }
                                span { {trainer_name} }
                            }
                        } else {
                            Link { to: "/login", class: "os-link-btn", "Entrar" }
                            Link { to: "/register", class: "os-primary-btn", "Criar conta" }
                        }
                    }
                }

                if (menu_open)() {
                    button {
                        r#type: "button",
                        class: "os-drawer-scrim",
                        aria_label: "Fechar menu",
                        onclick: move |_| close_sidebar.call(()),
                    }
                    aside { id: "os-drawer", class: "os-drawer", aria_label: "Menu principal",
                        div { class: "os-drawer-head",
                            Link { to: "/", class: "os-brand", onclick: move |_| close_sidebar.call(()),
                                BrandMark { class: "os-brand-mark" }
                                span { class: "os-brand-copy", "Claudemon" }
                            }
                            button {
                                r#type: "button",
                                onclick: move |_| close_sidebar.call(()),
                                aria_label: "Fechar menu",
                                CloseIcon {}
                            }
                        }
                        nav { class: "os-drawer-nav", aria_label: "Navegação principal",
                            for (href, label) in NAV_ITEMS {
                                {
                                    let is_current = active == href;
                                    let class = if is_current { "is-active" } else { "" };
                                    rsx! {
                                        Link {
                                            key: "{href}",
                                            to: href,
                                            class: "{class}",
                                            onclick: move |_| close_sidebar.call(()),
                                            NavIcon { href: href.to_string() }
                                            span { {label} }
                                        }
                                    }
                                }
                            }
                            Link { to: "/perfil", onclick: move |_| close_sidebar.call(()),
                                AccountIcon {}
                                span { if signed_in { "Conta" } else { "Entrar / Conta" } }
                            }
                        }
                        div { class: "os-drawer-actions",
                            if signed_in {
                                Link { to: "/perfil", class: "os-primary-btn", onclick: move |_| close_sidebar.call(()), "Minha conta" }
                            } else {
                                Link { to: "/login", class: "os-link-btn", onclick: move |_| close_sidebar.call(()), "Entrar" }
                                Link { to: "/register", class: "os-primary-btn", onclick: move |_| close_sidebar.call(()), "Criar conta" }
                            }
                        }
                        div { class: "os-drawer-legal",
                            p { {FAN_NOTICE} }
                            nav { aria_label: "Links legais",
                                for (href, label) in LEGAL_LINKS {
                                    Link { key: "{href}", to: href, onclick: move |_| close_sidebar.call(()), {label} }
                                }
                            }
                        }
                    }
                }

                main { id: "dex-main", class: "os-main", tabindex: "-1",
                    Outlet::<Route> {}
                }

                footer { class: "os-footer",
                    p { {FAN_NOTICE} }
                    nav { aria_label: "Links legais",
                        for (href, label) in LEGAL_LINKS {
                            Link { key: "{href}", to: href, {label} }
                        }
                    }
                }
            }
        }
    }
}

pub fn active_section(route: &Route) -> &'static str {
    match route {
        Route::Home { .. } => "/",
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
