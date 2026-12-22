use laravel::view::View;

use crate::http::handlers::pages;

pub async fn privacy() -> View {
    pages::shell(
        "Política de privacidade",
        "Como o Claudemon trata seus dados e seus direitos de privacidade.",
    )
}

pub async fn terms() -> View {
    pages::shell("Termos de uso", "Regras de uso do Claudemon e aviso de projeto de fã.")
}

pub async fn cookies() -> View {
    pages::shell(
        "Política de cookies",
        "Cookies essenciais usados pelo Claudemon e como controlá-los.",
    )
}

pub async fn contact() -> View {
    pages::shell(
        "Contato",
        "Fale com o projeto para dúvidas de privacidade ou remoção de conteúdo.",
    )
}
