use laravel::console::{Console, command};
use laravel::model::create;

use crate::jobs::IndexDocuments;
use crate::models::NewsSource;
use crate::services::news_ingest;

/// Importa os feeds configurados como rascunhos para revisão.
#[command("news:sync")]
pub async fn sync(
    /// Slug de uma fonte específica; sem valor, sincroniza todas as ativas.
    source: Option<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    let sources = match source {
        Some(slug) => NewsSource::query().filter(NewsSource::slug.eq(slug)).get().await?,
        None => {
            NewsSource::query()
                .filter(NewsSource::active.eq(true))
                .order_by(NewsSource::name)
                .get()
                .await?
        }
    };

    if sources.is_empty() {
        console.warn("Nenhuma fonte de notícias configurada.");
        return Ok(());
    }

    let mut created = 0;

    for source in sources {
        match news_ingest::run_source(source.id).await {
            Ok(summary) => {
                created += summary.created;
                console.success(format!(
                    "{}: {} encontrados, {} criados, {} ignorados, {} falhas.",
                    source.name, summary.found, summary.created, summary.skipped, summary.failed
                ));
            }
            Err(error) => console.error(format!("{}: {error}", source.name)),
        }
    }

    if created > 0 {
        IndexDocuments.dispatch().await?;
    }

    Ok(())
}

/// Cadastra uma fonte RSS/Atom para ingestão.
#[command("news:source:add")]
pub async fn add_source(
    /// Nome exibido da fonte.
    name: String,
    /// URL do feed RSS ou Atom.
    feed_url: String,
    /// URL pública do site da fonte.
    #[arg(long)]
    site_url: Option<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    if !news_ingest::is_safe_public_url(&feed_url) {
        console.error("O feed precisa ser uma URL pública HTTP(S); endereços internos não são permitidos.");

        return Ok(());
    }

    let base = news_ingest::slugify(&name);
    let mut slug = base.clone();
    let mut attempt = 2;

    while NewsSource::query().filter(NewsSource::slug.eq(&slug)).exists().await? {
        slug = format!("{base}-{attempt}");
        attempt += 1;
    }

    let source = create!(NewsSource {
        name,
        slug,
        feed_url,
        site_url,
        language: "pt-BR",
        active: true,
        last_fetched_at: None,
    })
    .await?;

    console.success(format!(
        "Fonte `{}` criada (slug `{}`). Rode `news:sync {}` para importar.",
        source.name, source.slug, source.slug
    ));

    Ok(())
}
