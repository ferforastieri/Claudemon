use laravel::testing::prelude::*;

#[laravel::test]
async fn robots_txt_blocks_private_areas_and_points_to_the_sitemap(app: Application) {
    app.get("/robots.txt")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/plain")
        .assert_see("Disallow: /admin")
        .assert_see("Disallow: /perfil")
        .assert_see("Sitemap:");
}

#[laravel::test]
async fn sitemap_lists_the_public_pages(app: Application) {
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "application/xml")
        .assert_see("<urlset")
        .assert_see("/pokedex")
        .assert_see("/cartas")
        .assert_see("/competitivo")
        .assert_see("/privacidade");
}

#[laravel::test]
async fn public_pages_have_canonical_and_social_metadata(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("head", |head: Vec<String>| {
            head.iter().any(|tag| tag.contains("rel=\"canonical\""))
                && head.iter().any(|tag| tag.contains("og:type"))
                && head.iter().any(|tag| tag.contains("twitter:card"))
        });
}

#[laravel::test]
async fn private_pages_are_hidden_from_robots(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("head", |head: Vec<String>| {
            head.iter().any(|tag| tag.contains("noindex"))
        });

    app.get("/admin/noticias").await.assert_redirect_to("/login");
}
