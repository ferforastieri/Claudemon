#![allow(unreachable_code)]

use dioxus::prelude::*;

use crate::pages::*;
use crate::types::{SessionData, User};

pub mod android_picker;
pub mod api;
pub mod components;
#[cfg(feature = "server")]
pub mod config;
#[cfg(feature = "server")]
pub mod db;
#[cfg(feature = "server")]
pub mod error;
pub mod format;
pub mod grading_pending;
pub mod keyboard;
pub mod pages;
pub mod rpc;
pub mod safe_area;
#[cfg(feature = "server")]
pub mod server;
#[cfg(feature = "server")]
pub mod services;
#[cfg(feature = "server")]
pub mod sqlx;
pub mod types;

#[derive(Clone, Copy, PartialEq)]
pub struct AppState {
    pub user: Signal<Option<User>>,
    pub authenticated: Signal<bool>,
    pub flash: Signal<Option<String>>,
}

#[derive(Routable, Clone, PartialEq, Debug)]
#[rustfmt::skip]
pub enum Route {
    #[layout(components::AppLayout)]
    #[route("/?:conversation")]
    Home { conversation: Option<i64> },
    #[route("/avaliacao")]
    GradingPage {},
    #[route("/certificado/:code")]
    CertificatePage { code: String },
    #[route("/pokedex")]
    PokedexIndex {},
    #[route("/pokedex/:pokemon")]
    PokedexShow { pokemon: String },
    #[route("/cartas?:set&:domain&:page")]
    CardsIndex { set: Option<String>, domain: Option<String>, page: Option<u32> },
    #[route("/cartas/:card")]
    CardsShow { card: String },
    #[route("/noticias?:source&:from&:to&:page")]
    NewsIndex { source: Option<String>, from: Option<String>, to: Option<String>, page: Option<u32> },
    #[route("/noticias/:slug")]
    NewsShow { slug: String },
    #[route("/competitivo?:generation&:format&:month&:rating")]
    CompetitiveIndex { generation: Option<String>, format: Option<String>, month: Option<String>, rating: Option<String> },
    #[route("/competitivo/:usage")]
    CompetitiveShow { usage: i64 },
    #[route("/privacidade")]
    Privacy {},
    #[route("/termos")]
    Terms {},
    #[route("/cookies")]
    Cookies {},
    #[route("/contato")]
    LegalContact {},
    #[route("/login")]
    Login {},
    #[route("/register")]
    Register {},
    #[route("/perfil")]
    Profile {},
    #[route("/times")]
    TeamsIndex {},
    #[route("/times/novo")]
    TeamNew {},
    #[route("/times/:team/editar")]
    TeamEdit { team: i64 },
    #[route("/times/:team/analise")]
    TeamAnalysis { team: i64 },
    #[route("/times/:team")]
    TeamShow { team: i64 },
    #[route("/times/publico/:token")]
    PublicTeam { token: String },
    #[route("/admin/noticias")]
    AdminNewsIndex {},
    #[route("/admin/noticias/:article")]
    AdminNewsShow { article: i64 },
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

#[cfg(not(feature = "server"))]
fn launch_client() {
    #[cfg(not(feature = "web"))]
    dioxus::fullstack::set_server_url(env!("CLAUDEMON_API_URL"));
    dioxus::launch(app);
}

#[cfg(all(not(feature = "server"), target_os = "android"))]
#[unsafe(no_mangle)]
pub extern "Rust" fn android_main(android_app: android_activity::AndroidApp) {
    use std::sync::atomic::{AtomicBool, Ordering};

    static INITIALIZED: AtomicBool = AtomicBool::new(false);
    if INITIALIZED.swap(true, Ordering::SeqCst) {
        return;
    }
    dioxus::native::set_android_app(android_app);
    launch_client();
}

pub fn main() {
    #[cfg(feature = "server")]
    {
        let _ = dotenvy::dotenv();
        let args: Vec<String> = std::env::args().collect();
        if args.len() > 1 {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("tokio runtime");
            if runtime.block_on(crate::server::run_cli(&args)) {
                return;
            }
        }
        dioxus::serve(|| async move {
            let router = dioxus::server::router(app)
                .layer(dioxus::server::axum::extract::DefaultBodyLimit::max(28 * 1024 * 1024));
            Ok(router)
        });
    }

    #[cfg(all(not(feature = "server"), not(target_os = "android")))]
    {
        launch_client();
    }
}

fn stylesheet_url() -> String {
    asset!("/assets/app.css").to_string()
}

#[component]
fn app() -> Element {
    let state = AppState {
        user: use_signal(|| None),
        authenticated: use_signal(|| false),
        flash: use_signal(|| None),
    };
    use_context_provider(|| state);
    let safe_area = safe_area::use_safe_area();
    use_context_provider(|| safe_area);
    let stylesheet = stylesheet_url();
    let body_font = asset!("/assets/brand/archivo.woff2");
    let heading_font = asset!("/assets/brand/barlow-condensed.woff2");
    let fonts = format!(
        "@font-face{{font-family:Archivo;src:url({body_font});font-weight:100 900;font-display:swap}} @font-face{{font-family:Barlow;src:url({heading_font});font-weight:800;font-display:swap}}"
    );

    use_effect(move || {
        #[cfg(feature = "web")]
        {
            if let Some(boot) = web_sys::window()
                .and_then(|window| window.document())
                .and_then(|document| document.query_selector(".boot-screen").ok().flatten())
            {
                boot.remove();
            }
        }
    });

    use_resource(move || async move {
        if let Ok(session) = api::session().await {
            apply_session(state, session);
        }
    });

    rsx! {
        document::Title { "Ziken TVCG" }
        document::Link { rel: "icon", r#type: "image/svg+xml", href: asset!("/assets/brand/ziken-favicon.svg") }
        document::Style { "{fonts}" }
        document::Stylesheet { href: stylesheet }
        Router::<Route> {}
    }
}

pub fn apply_session(mut state: AppState, session: SessionData) {
    api::set_csrf_token(session.csrf_token);
    if let Some(status) = session.status {
        state.flash.set(Some(status));
    }
    state.user.set(session.user);
    state.authenticated.set(session.authenticated);
}
