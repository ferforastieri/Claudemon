use laravel::console::{Console, command};

use crate::services::competitive_sync;

/// Importa um recorte mensal de estatísticas do Smogon.
#[command("competitive:sync")]
pub async fn sync(
    /// Mês no formato AAAA-MM.
    month: String,
    /// Código do formato, como gen9ou.
    format: String,
    /// Cutoff de rating, como 1825.
    rating: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let outcome = competitive_sync::run(&month, &format, &rating).await?;

    if outcome.skipped {
        console.info(format!(
            "{} {} {}: checksum igual, nada foi alterado.",
            month, format, rating
        ));
    } else {
        console.success(format!(
            "{} {} {}: {} Pokémon e {} linhas importadas.",
            month, format, rating, outcome.usage, outcome.entries
        ));
    }

    Ok(())
}
