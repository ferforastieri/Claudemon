use laravel::console::{Console, command};

use crate::services::cards_sync;
use crate::services::tcgdex::Domain;

/// Synchronize trading cards from TCGdex into the database.
#[command("cards:sync")]
pub async fn sync(
    /// Domain to synchronize: tcg, pocket, or all.
    #[arg(default_value = "all")]
    domain: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let domains = match domain.as_str() {
        "pocket" => vec![Domain::Pocket],
        "tcg" => vec![Domain::Tcg],
        _ => vec![Domain::Tcg, Domain::Pocket],
    };

    for domain in domains {
        let summary = cards_sync::run(domain).await?;

        console.success(format!(
            "Cards sync ({}): {} sets created, {} sets updated, {} cards created, {} cards updated, {} cards skipped, {} snapshots, {} failed.",
            domain.as_str(),
            summary.sets_created,
            summary.sets_updated,
            summary.cards_created,
            summary.cards_updated,
            summary.cards_skipped,
            summary.snapshots_created,
            summary.failed
        ));
    }

    Ok(())
}
