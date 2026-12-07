use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, OgType, TwitterCard};
use laravel::http::middleware::{LimitBody, LimitUploads};
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, add_canonical_origin, add_security_headers};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_head(|head, config| {
            head.defaults(
                Head::new()
                    .description("Pokédex, cartas, preços e estatísticas competitivas de Pokémon.")
                    .canonical()
                    .og_type(OgType::Website)
                    .og_site_name(&config.app.name)
                    .twitter_card(TwitterCard::SummaryLargeImage),
            );
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware
                .trust_hosts(["claudemon.vira.ia.br", "claudemon.fer.tec.br"])
                .trust_proxies(["127.0.0.1", "::1"])
                .append(add_canonical_origin)
                .append(add_security_headers)
                .append(LimitBody::megabytes(1))
                .append(LimitUploads::megabytes(2))
                .web(|web| {
                    web.append(inertia::middleware(HandleInertiaRequests));
                });
        })
}

pub fn create() -> Application {
    configure().create()
}
