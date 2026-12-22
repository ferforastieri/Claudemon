use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{
    account, auth, cards, chat, competitive, home, news, news_admin, passwords, pokedex, profile, search, session,
    teams, verification,
};

pub fn routes(route: &mut Router) {
    route.get("/api/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/api/session", session::show);
    route.get("/api/home", home::index);
    route
        .get("/api/pokedex", pokedex::index)
        .middleware(Throttle::per_minute(60).bucket("search"));
    route.get("/api/pokedex/{pokemon}", pokedex::show);
    route
        .get("/api/cartas", cards::index)
        .middleware(Throttle::per_minute(60).bucket("search"));
    route.get("/api/cartas/{card}", cards::show);
    route
        .get("/api/buscar", search::index)
        .middleware(Throttle::per_minute(60).bucket("search"));
    route.get("/api/noticias", news::index);
    route.get("/api/noticias/{slug}", news::show);
    route.get("/api/competitivo", competitive::index);
    route.get("/api/competitivo/{usage}", competitive::show);
    route.get("/api/times/publico/{token}", teams::public_show);

    route.post("/api/login", auth::login);
    route.post("/api/register", auth::register);
    route.post("/api/forgot-password", passwords::send_reset_link);
    route.get("/api/reset-password/{token}", passwords::show_reset_password);
    route.post("/api/reset-password", passwords::reset_password);

    route.middleware(Authenticate).group(|route| {
        route.post("/api/logout", auth::logout);
        route
            .post("/api/verify-email", verification::resend)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route.get("/api/chat", chat::show);
        route
            .post("/api/chat", chat::store)
            .middleware(Throttle::per_minute(10).bucket("chat"));

        route.get("/api/profile", profile::show);
        route
            .post("/api/profile", profile::update)
            .middleware(Throttle::per_minute(10).bucket("profile"));
        route
            .post("/api/profile/password", profile::update_password)
            .middleware(Throttle::per_minute(5).bucket("password"));
        route
            .get("/api/account/export", account::export)
            .middleware(Throttle::per_minute(5).bucket("export"));
        route
            .post("/api/account/delete", account::destroy)
            .middleware(Throttle::per_minute(3).bucket("delete-account"));

        route.get("/api/teams", teams::index);
        route.get("/api/teams/new", teams::create_form);
        route
            .post("/api/teams", teams::store)
            .middleware(Throttle::per_minute(10).bucket("teams"));
        route.get("/api/teams/{team}/edit", teams::edit);
        route.get("/api/teams/{team}/analysis", teams::analysis);
        route.get("/api/teams/{team}", teams::show);
        route
            .put("/api/teams/{team}", teams::update)
            .middleware(Throttle::per_minute(10).bucket("teams"));
        route
            .delete("/api/teams/{team}", teams::destroy)
            .middleware(Throttle::per_minute(10).bucket("teams"));
        route
            .post("/api/teams/{team}/analysis", teams::damage)
            .middleware(Throttle::per_minute(30).bucket("team-analysis"));

        route.get("/api/admin/news", news_admin::index);
        route.get("/api/admin/news/{article}", news_admin::show);
        route
            .post("/api/admin/news/{article}/publish", news_admin::publish)
            .middleware(Throttle::per_minute(30).bucket("admin-writes"));
        route
            .post("/api/admin/news/{article}/reject", news_admin::reject)
            .middleware(Throttle::per_minute(30).bucket("admin-writes"));
        route
            .post("/api/admin/sources", news_admin::store_source)
            .middleware(Throttle::per_minute(10).bucket("admin-sources"));
        route
            .post("/api/admin/sources/{source}/retry", news_admin::retry_source)
            .middleware(Throttle::per_minute(10).bucket("admin-retry"));
    });
}
