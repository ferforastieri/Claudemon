use laravel::prelude::*;

use crate::http::handlers::{cards, home, pokedex};

pub fn routes(route: &mut Router) {
    route.get("/", home::index);
    route.get("/pokedex", pokedex::index);
    route.get("/pokedex/{pokemon}", pokedex::show);
    route.get("/cartas", cards::index);
    route.get("/cartas/{card}", cards::show);

    route.fallback(async || laravel::abort(404));
}
