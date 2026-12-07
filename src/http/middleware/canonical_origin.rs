use laravel::head::{self, Head};
use laravel::http::{Next, Request, Response, middleware};

#[middleware]
pub async fn canonical_origin(request: Request, next: Next) -> Response {
    let app_url = laravel::config().app.url.trim_end_matches('/').to_string();
    let path = request.uri().path();

    head::merge(Head::new().canonical_url(format!("{app_url}{path}")));

    next.run(request).await
}
