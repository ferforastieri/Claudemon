pub mod ai_chat;
pub mod cards;
pub mod cards_sync;
pub mod competitive;
pub mod competitive_sync;
pub mod damage;
pub mod embeddings;
pub mod grading;
pub mod http;
pub mod news;
pub mod news_ingest;
pub mod pokeapi;
pub mod pokedex;
pub mod pokemon_sync;
pub mod rag;
pub mod search;
pub mod tcgdex;
pub mod teams;
pub mod tools;

pub fn species_key(name: &str) -> String {
    name.chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .map(|character| character.to_ascii_lowercase())
        .collect()
}
