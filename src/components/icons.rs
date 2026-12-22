use dioxus::prelude::*;

fn icon_class(class: &str) -> String {
    if class.is_empty() {
        "os-icon".to_string()
    } else {
        format!("os-icon {class}")
    }
}

macro_rules! stroke_icon {
    ($name:ident, $($path:expr),+ $(,)?) => {
        #[component]
        pub fn $name(#[props(default)] class: String) -> Element {
            let class = icon_class(&class);
            rsx! {
                svg {
                    view_box: "0 0 24 24",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "1.8",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                    class: "{class}",
                    $(
                        path { d: $path }
                    )+
                }
            }
        }
    };
}

#[component]
pub fn BrandMark(#[props(default)] class: String) -> Element {
    let class = icon_class(&class);
    rsx! {
        svg { view_box: "0 0 32 32", fill: "none", class: "{class}",
            rect { x: "2", y: "2", width: "28", height: "28", rx: "8", fill: "#d7263d" }
            path { d: "M10 9h12v14H10z", stroke: "#fffdf5", stroke_width: "2", stroke_linejoin: "round" }
            circle { cx: "16", cy: "16", r: "4.5", fill: "#fffdf5" }
            path { d: "M11.5 16h9", stroke: "#d7263d", stroke_width: "1.8" }
            circle { cx: "16", cy: "16", r: "1.7", fill: "#d7263d" }
        }
    }
}

/* Menu = Poké Ball */
#[component]
pub fn MenuIcon(#[props(default)] class: String) -> Element {
    let class = icon_class(&class);
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round", class: "{class}",
            circle { cx: "12", cy: "12", r: "8.5" }
            path { d: "M3.8 12h16.4" }
            circle { cx: "12", cy: "12", r: "3" }
        }
    }
}

/* Chat = speech bubble with Poké Ball seal */
stroke_icon!(ChatIcon, "M4 5.5h16v11H9l-4 3v-3H4z", "M8 10h8M8 13h5",);

/* Pokédex device with lens */
#[component]
pub fn DexIcon(#[props(default)] class: String) -> Element {
    let class = icon_class(&class);
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round", class: "{class}",
            rect { x: "4", y: "3", width: "16", height: "18", rx: "3" }
            circle { cx: "12", cy: "10", r: "3.2" }
            path { d: "M7 17h10M8 6.5h.01" }
        }
    }
}

/* Cards = TCG card stack with energy star */
stroke_icon!(
    CardsIcon,
    "M7 4h12v16H7z",
    "M4 7v13a2 2 0 0 0 2 2h9",
    "M13 8l1.2 2.4 2.6.4-1.9 1.8.5 2.6L13 13.9l-2.4 1.3.5-2.6L9.2 10.8l2.6-.4z",
);

/* Binder = card album with rings */
#[component]
pub fn BinderIcon(#[props(default)] class: String) -> Element {
    let class = icon_class(&class);
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round", class: "{class}",
            rect { x: "4", y: "3", width: "16", height: "18", rx: "2.5" }
            path { d: "M9 3v18M4 9h16M4 15h16" }
            circle { cx: "16", cy: "6.5", r: "0.8", fill: "currentColor", stroke: "none" }
        }
    }
}

/* Competitive = trophy cup */
stroke_icon!(
    ChartIcon,
    "M8 4h8v2h2v3a4 4 0 0 1-4 4h-4a4 4 0 0 1-4-4V6h2z",
    "M6 6H4v2a3 3 0 0 0 3 3M18 6h2v2a3 3 0 0 1-3 3",
    "M12 13v4M8 20h8M9 17h6",
);

/* Teams = three Poké Balls */
#[component]
pub fn TeamIcon(#[props(default)] class: String) -> Element {
    let class = icon_class(&class);
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.7", stroke_linecap: "round", stroke_linejoin: "round", class: "{class}",
            circle { cx: "8", cy: "8", r: "3" }
            path { d: "M5 8h6" }
            circle { cx: "8", cy: "8", r: "1" }
            circle { cx: "16", cy: "8", r: "3" }
            path { d: "M13 8h6" }
            circle { cx: "16", cy: "8", r: "1" }
            circle { cx: "12", cy: "16", r: "3" }
            path { d: "M9 16h6" }
            circle { cx: "12", cy: "16", r: "1" }
        }
    }
}

/* Account = trainer card */
#[component]
pub fn AccountIcon(#[props(default)] class: String) -> Element {
    let class = icon_class(&class);
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round", class: "{class}",
            rect { x: "3", y: "5", width: "18", height: "14", rx: "2.5" }
            circle { cx: "8.5", cy: "11", r: "2" }
            path { d: "M6 16c.6-1.5 1.8-2.2 2.5-2.2S10.4 14.5 11 16M13 10h5M13 13h4" }
        }
    }
}

/* News = newspaper with Poké Ball emblem */
#[component]
pub fn NewsIcon(#[props(default)] class: String) -> Element {
    let class = icon_class(&class);
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round", class: "{class}",
            path { d: "M4 5h16v14H4zM4 9h16" }
            circle { cx: "8", cy: "13", r: "2.2" }
            path { d: "M8 10.8v4.4M13 12h4M13 15h4" }
        }
    }
}

/* Search = Poké Ball magnifier */
#[component]
pub fn SearchIcon(#[props(default)] class: String) -> Element {
    let class = icon_class(&class);
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round", class: "{class}",
            circle { cx: "10.5", cy: "10.5", r: "6.5" }
            path { d: "M6 10.5h9M16.5 16.5L21 21" }
            circle { cx: "10.5", cy: "10.5", r: "2.2" }
        }
    }
}

/* AI = Technical Machine disc */
#[component]
pub fn TmIcon(#[props(default)] class: String) -> Element {
    let class = icon_class(&class);
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round", class: "{class}",
            circle { cx: "12", cy: "12", r: "8" }
            circle { cx: "12", cy: "12", r: "2.5" }
            path { d: "M12 4v3M12 17v3M4 12h3M17 12h3" }
        }
    }
}

/* Card scanner = Pokédex camera */
#[component]
pub fn ScannerIcon(#[props(default)] class: String) -> Element {
    let class = icon_class(&class);
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round", class: "{class}",
            path { d: "M4 8h3l1.5-2h7L17 8h3v11H4z" }
            circle { cx: "12", cy: "13", r: "3.2" }
        }
    }
}

stroke_icon!(PlusIcon, "M12 5v14M5 12h14");
stroke_icon!(SendIcon, "M12 19V5M6 11l6-6 6 6");
stroke_icon!(ChevronIcon, "M9 5l6 7-6 7");
stroke_icon!(CloseIcon, "M6 6l12 12M18 6L6 18");
stroke_icon!(ArrowLeftIcon, "M19 12H5M11 6l-6 6 6 6");
stroke_icon!(ArrowRightIcon, "M5 12h14M13 6l6 6-6 6");

#[component]
pub fn MailIcon(#[props(default)] class: String) -> Element {
    let class = icon_class(&class);
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round", class: "{class}",
            rect { x: "3", y: "5", width: "18", height: "14", rx: "2" }
            path { d: "M4 7l8 6 8-6" }
        }
    }
}
