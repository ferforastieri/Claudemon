#![allow(unreachable_code)]

use dioxus::prelude::*;

use crate::pages::*;
use crate::types::{SessionData, User};

pub mod api;
pub mod components;
pub mod format;
pub mod pages;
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
    #[route("/")]
    Home {},
    #[route("/pokedex?:q&:page")]
    PokedexIndex { q: Option<String>, page: Option<u32> },
    #[route("/pokedex/:pokemon")]
    PokedexShow { pokemon: String },
    #[route("/cartas?:q&:domain&:page")]
    CardsIndex { q: Option<String>, domain: Option<String>, page: Option<u32> },
    #[route("/cartas/:card")]
    CardsShow { card: String },
    #[route("/buscar?:q")]
    SearchIndex { q: Option<String> },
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
    #[route("/forgot-password")]
    ForgotPassword {},
    #[route("/reset-password/:token?:email")]
    ResetPassword { token: String, email: Option<String> },
    #[route("/verify-email")]
    VerifyEmail {},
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

pub fn main() {
    dioxus::launch(App);
}

fn stylesheet_url() -> String {
    asset!("/assets/app.css").to_string()
}

#[component]
fn App() -> Element {
    let state = AppState {
        user: use_signal(|| None),
        authenticated: use_signal(|| false),
        flash: use_signal(|| None),
    };
    use_context_provider(|| state);
    let stylesheet = stylesheet_url();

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
