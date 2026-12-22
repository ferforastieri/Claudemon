use laravel::http::{Next, Request, Response, middleware};

#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let config = laravel::config();
    let response = next.run(request).await;
    let csp = if config.app.debug {
        "default-src 'self' http://localhost:* http://127.0.0.1:*; script-src 'self' 'unsafe-inline' 'unsafe-eval' 'wasm-unsafe-eval' http://localhost:* http://127.0.0.1:*; style-src 'self' 'unsafe-inline' http://localhost:* http://127.0.0.1:*; img-src 'self' data: https:; font-src 'self' data: https://fonts.bunny.net; connect-src 'self' ws://localhost:* ws://127.0.0.1:* http://localhost:* http://127.0.0.1:* https:; frame-ancestors 'none'; base-uri 'self'; form-action 'self'"
    } else {
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: https:; font-src 'self' data: https://fonts.bunny.net; connect-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'; upgrade-insecure-requests"
    };

    let mut response = response
        .with_header("content-security-policy", csp)
        .with_header("x-content-type-options", "nosniff")
        .with_header("x-frame-options", "DENY")
        .with_header("referrer-policy", "strict-origin-when-cross-origin")
        .with_header(
            "permissions-policy",
            "camera=(), microphone=(), geolocation=(), payment=()",
        );

    if config.app.url.starts_with("https://") {
        response = response.with_header("strict-transport-security", "max-age=31536000; includeSubDomains");
    }

    response
}
