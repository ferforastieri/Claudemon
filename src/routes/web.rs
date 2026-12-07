use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::Head;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    account, auth, cards, chat, competitive, home, legal, news, news_admin, passwords, pokedex, profile, search, seo,
    teams, verification,
};

pub fn routes(route: &mut Router) {
    route.get("/", home::index);
    route
        .get("/pokedex", pokedex::index)
        .middleware(Throttle::per_minute(60).bucket("search"));
    route.get("/pokedex/{pokemon}", pokedex::show);

    route
        .get("/cartas", cards::index)
        .middleware(Throttle::per_minute(60).bucket("search"));
    route.get("/cartas/{card}", cards::show);
    route
        .get("/buscar", search::index)
        .middleware(Throttle::per_minute(60).bucket("search"));
    route.get("/noticias", news::index);
    route.get("/noticias/{slug}", news::show);
    route.get("/privacidade", legal::privacy);
    route.get("/termos", legal::terms);
    route.get("/cookies", legal::cookies);
    route.get("/contato", legal::contact);
    route.get("/robots.txt", seo::robots);
    route.get("/sitemap.xml", seo::sitemap);
    route.get("/competitivo", competitive::index);
    route.get("/competitivo/{usage}", competitive::show);
    route.get("/times/publico/{token}", teams::public_show);

    route
        .middleware(RedirectIfAuthenticated)
        .with_head(Head::new().hidden_from_robots())
        .group(|route| {
            route.get("/login", auth::show_login);
            route.post("/login", auth::login);
            route.get("/register", auth::show_register);
            route.post("/register", auth::register);
            route.get("/forgot-password", passwords::show_forgot_password);
            route.post("/forgot-password", passwords::send_reset_link);
            route.get("/reset-password/{token}", passwords::show_reset_password);
            route.post("/reset-password", passwords::reset_password);
        });

    route
        .middleware(Authenticate)
        .with_head(Head::new().hidden_from_robots())
        .group(|route| {
            route.post("/logout", auth::logout);

            route.get("/verify-email", verification::notice);
            route
                .post("/verify-email", verification::resend)
                .middleware(Throttle::per_minute(6).bucket("verification-resend"));
            route
                .get("/verify-email/{id}/{hash}", verification::verify)
                .middleware(Throttle::per_minute(6).bucket("verification-verify"));

            route
                .post("/chat", chat::store)
                .middleware(Throttle::per_minute(10).bucket("chat"));

            route.get("/times", teams::index);
            route.get("/times/novo", teams::create_form);
            route
                .post("/times", teams::store)
                .middleware(Throttle::per_minute(10).bucket("teams"));
            route.get("/times/{team}", teams::show);
            route.get("/times/{team}/editar", teams::edit);
            route.get("/times/{team}/analise", teams::analysis);
            route
                .post("/times/{team}/analise", teams::damage)
                .middleware(Throttle::per_minute(30).bucket("team-analysis"));
            route
                .put("/times/{team}", teams::update)
                .middleware(Throttle::per_minute(10).bucket("teams"));
            route
                .delete("/times/{team}", teams::destroy)
                .middleware(Throttle::per_minute(10).bucket("teams"));

            route.get("/perfil", profile::show);
            route
                .post("/perfil", profile::update)
                .middleware(Throttle::per_minute(10).bucket("profile"));
            route
                .post("/perfil/senha", profile::update_password)
                .middleware(Throttle::per_minute(5).bucket("password"));
            route
                .get("/conta/dados", account::export)
                .middleware(Throttle::per_minute(5).bucket("export"));
            route
                .post("/conta/excluir", account::destroy)
                .middleware(Throttle::per_minute(3).bucket("delete-account"));

            route.get("/admin/noticias", news_admin::index);
            route.get("/admin/noticias/{article}", news_admin::show);
            route
                .post("/admin/noticias/{article}/publicar", news_admin::publish)
                .middleware(Throttle::per_minute(30).bucket("admin-writes"));
            route
                .post("/admin/noticias/{article}/rejeitar", news_admin::reject)
                .middleware(Throttle::per_minute(30).bucket("admin-writes"));
            route
                .post("/admin/fontes", news_admin::store_source)
                .middleware(Throttle::per_minute(10).bucket("admin-sources"));
            route
                .post("/admin/fontes/{source}/retry", news_admin::retry_source)
                .middleware(Throttle::per_minute(10).bucket("admin-retry"));
        });

    route.fallback(async || laravel::abort(404));
}
