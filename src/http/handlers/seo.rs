use laravel::prelude::*;

pub async fn robots() -> Response {
    let base = laravel::config().app.url.trim_end_matches('/').to_string();
    let body = format!(
        "User-agent: *\nAllow: /\nDisallow: /admin\nDisallow: /perfil\nDisallow: /conta\nDisallow: /login\nDisallow: /register\nDisallow: /forgot-password\nDisallow: /reset-password\nDisallow: /verify-email\nNoindex: /admin\nNoindex: /perfil\n\nSitemap: {base}/sitemap.xml\n"
    );

    body.with_header("content-type", "text/plain; charset=utf-8")
        .into_response()
}

pub async fn sitemap() -> Response {
    let base = laravel::config().app.url.trim_end_matches('/').to_string();
    let paths = [
        "/",
        "/pokedex",
        "/cartas",
        "/competitivo",
        "/privacidade",
        "/termos",
        "/cookies",
        "/contato",
    ];
    let urls = paths
        .iter()
        .map(|path| format!("  <url><loc>{base}{path}</loc></url>"))
        .collect::<Vec<_>>()
        .join("\n");
    let body = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{urls}\n</urlset>\n"
    );

    body.with_header("content-type", "application/xml; charset=utf-8")
        .into_response()
}
