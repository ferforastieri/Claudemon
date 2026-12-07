use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};

pub async fn privacy() -> Page {
    legal_head(
        "Política de privacidade",
        "Como o Claudemon trata seus dados e seus direitos de privacidade.",
    );
    inertia::render("Legal/Privacy", props! {})
}

pub async fn terms() -> Page {
    legal_head("Termos de uso", "Regras de uso do Claudemon e aviso de projeto de fã.");
    inertia::render("Legal/Terms", props! {})
}

pub async fn cookies() -> Page {
    legal_head(
        "Política de cookies",
        "Cookies essenciais usados pelo Claudemon e como controlá-los.",
    );
    inertia::render("Legal/Cookies", props! {})
}

pub async fn contact() -> Page {
    legal_head(
        "Contato",
        "Fale com o projeto para dúvidas de privacidade ou remoção de conteúdo.",
    );
    inertia::render("Legal/Contact", props! {})
}

fn legal_head(title: &str, description: &str) {
    head::merge(Head::new().title(title).description(description));
}
