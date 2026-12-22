use dioxus::prelude::*;

use crate::format::title_case;

pub fn sprite_fallback() -> String {
    asset!("/assets/brand/placeholder.svg").to_string()
}

pub fn brand_pixel(id: u32) -> String {
    match id {
        255 => asset!("/assets/brand/255-pixel.png").to_string(),
        256 => asset!("/assets/brand/256-pixel.png").to_string(),
        257 => asset!("/assets/brand/257-pixel.png").to_string(),
        _ => sprite_fallback(),
    }
}

fn preview_sprite(id: i64) -> String {
    match id {
        1 => asset!("/assets/brand/preview/1.png").to_string(),
        2 => asset!("/assets/brand/preview/2.png").to_string(),
        3 => asset!("/assets/brand/preview/3.png").to_string(),
        4 => asset!("/assets/brand/preview/4.png").to_string(),
        5 => asset!("/assets/brand/preview/5.png").to_string(),
        6 => asset!("/assets/brand/preview/6.png").to_string(),
        7 => asset!("/assets/brand/preview/7.png").to_string(),
        8 => asset!("/assets/brand/preview/8.png").to_string(),
        9 => asset!("/assets/brand/preview/9.png").to_string(),
        10 => asset!("/assets/brand/preview/10.png").to_string(),
        11 => asset!("/assets/brand/preview/11.png").to_string(),
        12 => asset!("/assets/brand/preview/12.png").to_string(),
        13 => asset!("/assets/brand/preview/13.png").to_string(),
        14 => asset!("/assets/brand/preview/14.png").to_string(),
        15 => asset!("/assets/brand/preview/15.png").to_string(),
        16 => asset!("/assets/brand/preview/16.png").to_string(),
        17 => asset!("/assets/brand/preview/17.png").to_string(),
        18 => asset!("/assets/brand/preview/18.png").to_string(),
        19 => asset!("/assets/brand/preview/19.png").to_string(),
        20 => asset!("/assets/brand/preview/20.png").to_string(),
        21 => asset!("/assets/brand/preview/21.png").to_string(),
        22 => asset!("/assets/brand/preview/22.png").to_string(),
        23 => asset!("/assets/brand/preview/23.png").to_string(),
        24 => asset!("/assets/brand/preview/24.png").to_string(),
        25 => asset!("/assets/brand/preview/25.png").to_string(),
        26 => asset!("/assets/brand/preview/26.png").to_string(),
        27 => asset!("/assets/brand/preview/27.png").to_string(),
        28 => asset!("/assets/brand/preview/28.png").to_string(),
        29 => asset!("/assets/brand/preview/29.png").to_string(),
        30 => asset!("/assets/brand/preview/30.png").to_string(),
        31 => asset!("/assets/brand/preview/31.png").to_string(),
        32 => asset!("/assets/brand/preview/32.png").to_string(),
        33 => asset!("/assets/brand/preview/33.png").to_string(),
        34 => asset!("/assets/brand/preview/34.png").to_string(),
        35 => asset!("/assets/brand/preview/35.png").to_string(),
        36 => asset!("/assets/brand/preview/36.png").to_string(),
        37 => asset!("/assets/brand/preview/37.png").to_string(),
        38 => asset!("/assets/brand/preview/38.png").to_string(),
        39 => asset!("/assets/brand/preview/39.png").to_string(),
        40 => asset!("/assets/brand/preview/40.png").to_string(),
        41 => asset!("/assets/brand/preview/41.png").to_string(),
        42 => asset!("/assets/brand/preview/42.png").to_string(),
        43 => asset!("/assets/brand/preview/43.png").to_string(),
        44 => asset!("/assets/brand/preview/44.png").to_string(),
        45 => asset!("/assets/brand/preview/45.png").to_string(),
        46 => asset!("/assets/brand/preview/46.png").to_string(),
        47 => asset!("/assets/brand/preview/47.png").to_string(),
        48 => asset!("/assets/brand/preview/48.png").to_string(),
        49 => asset!("/assets/brand/preview/49.png").to_string(),
        50 => asset!("/assets/brand/preview/50.png").to_string(),
        _ => sprite_fallback(),
    }
}

fn sprite_url(id: i64, shiny: bool) -> String {
    if !shiny && (1..=50).contains(&id) {
        return preview_sprite(id);
    }

    let folder = if shiny { "shiny/" } else { "" };
    format!("https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/{folder}{id}.png")
}

#[component]
pub fn PokedexSprite(
    #[props(default)] id: Option<i64>,
    name: String,
    #[props(default = "dex-sprite".to_string())] class: String,
    #[props(default = true)] decorative: bool,
    #[props(default = "lazy".to_string())] loading: String,
) -> Element {
    let source = id.map(|value| sprite_url(value, false)).unwrap_or_else(sprite_fallback);
    let fallback = sprite_fallback();
    let mut failed = use_signal(|| false);
    let src = if failed() { fallback } else { source };
    let alt = if decorative {
        String::new()
    } else {
        format!("Sprite de {}", title_case(&name))
    };

    rsx! {
        img {
            src: "{src}",
            alt: "{alt}",
            loading: "{loading}",
            decoding: "async",
            class: "{class}",
            onerror: move |_| failed.set(true),
        }
    }
}

#[component]
pub fn PokemonSprite(
    #[props(default)] id: Option<i64>,
    name: String,
    #[props(default)] shiny: bool,
    #[props(default = "h-12 w-12".to_string())] class: String,
    #[props(default)] image_class: String,
    #[props(default = true)] decorative: bool,
    #[props(default = "lazy".to_string())] loading: String,
) -> Element {
    let source = id.map(|value| sprite_url(value, shiny)).unwrap_or_else(sprite_fallback);
    let fallback = sprite_fallback();
    let mut failed = use_signal(|| false);
    let src = if failed() { fallback } else { source };
    let alt = if decorative {
        String::new()
    } else {
        format!("Sprite de {}", title_case(&name))
    };
    let frame_class = format!("sprite-frame shrink-0 overflow-hidden {class}");
    let image_classes = format!(
        "sprite-pixel object-contain transition-opacity duration-150 motion-reduce:transition-none opacity-100 {image_class}"
    );

    rsx! {
        span { class: frame_class,
            img {
                src: "{src}",
                alt: "{alt}",
                loading: "{loading}",
                decoding: "async",
                class: image_classes,
                onerror: move |_| failed.set(true),
            }
        }
    }
}
