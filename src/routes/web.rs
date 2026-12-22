use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::Head;
use laravel::prelude::*;

use crate::http::handlers::{legal, pages, seo, verification};

pub fn routes(route: &mut Router) {
    route.get("/", pages::home);
    route.get("/pokedex", pages::pokedex);
    route.get("/pokedex/{pokemon}", pages::pokedex_show);
    route.get("/cartas", pages::cards);
    route.get("/cartas/{card}", pages::cards_show);
    route.get("/buscar", pages::search);
    route.get("/noticias", pages::news);
    route.get("/noticias/{slug}", pages::news_show);
    route.get("/privacidade", legal::privacy);
    route.get("/termos", legal::terms);
    route.get("/cookies", legal::cookies);
    route.get("/contato", legal::contact);
    route.get("/robots.txt", seo::robots);
    route.get("/sitemap.xml", seo::sitemap);
    route.get("/competitivo", pages::competitive);
    route.get("/competitivo/{usage}", pages::competitive_show);
    route.get("/times/publico/{token}", pages::teams_public);

    route
        .middleware(RedirectIfAuthenticated)
        .with_head(Head::new().hidden_from_robots())
        .group(|route| {
            route.get("/login", pages::login);
            route.get("/register", pages::register);
            route.get("/forgot-password", pages::forgot_password);
            route.get("/reset-password/{token}", pages::reset_password);
        });

    route
        .middleware(Authenticate)
        .with_head(Head::new().hidden_from_robots())
        .group(|route| {
            route.get("/verify-email", verification::notice);
            route.get("/verify-email/{id}/{hash}", verification::verify);
            route.get("/times", pages::teams_index);
            route.get("/times/novo", pages::teams_new);
            route.get("/times/{team}/editar", pages::teams_edit);
            route.get("/times/{team}/analise", pages::teams_analysis);
            route.get("/times/{team}", pages::teams_show);
            route.get("/perfil", pages::profile);
            route.get("/admin/noticias", pages::admin_news_index);
            route.get("/admin/noticias/{article}", pages::admin_news_show);
        });

    route.fallback(async || laravel::abort(404));
}
