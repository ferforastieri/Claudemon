use laravel::inertia::{self, Page, props};

pub async fn privacy() -> Page {
    inertia::render("Legal/Privacy", props! {})
}

pub async fn terms() -> Page {
    inertia::render("Legal/Terms", props! {})
}

pub async fn cookies() -> Page {
    inertia::render("Legal/Cookies", props! {})
}

pub async fn contact() -> Page {
    inertia::render("Legal/Contact", props! {})
}
