use dioxus::prelude::*;

fn pixel_class(class: &str) -> String {
    if class.is_empty() {
        String::new()
    } else {
        class.to_string()
    }
}

macro_rules! solid_icon {
    ($name:ident, $path:expr) => {
        #[component]
        pub fn $name(#[props(default)] class: String) -> Element {
            let class = pixel_class(&class);
            rsx! {
                svg {
                    view_box: "0 0 16 16",
                    width: "16",
                    height: "16",
                    fill: "none",
                    shape_rendering: "crispEdges",
                    class: "{class}",
                    path { d: $path, fill: "currentColor" }
                }
            }
        }
    };
}

solid_icon!(MenuIcon, "M2 3h12v2H2zM2 7h12v2H2zM2 11h12v2H2z");
solid_icon!(ChevronIcon, "M5 3h2v2H5zM7 5h2v2H7zM9 7h2v2H9zM7 9h2v2H7zM5 11h2v2H5z");
solid_icon!(
    CloseIcon,
    "M3 2h2v2H3zM5 4h2v2H5zM7 6h2v2H7zM9 8h2v2H9zM11 10h2v2h-2zM3 12h2v2H3zM5 10h2v2H5zM9 4h2v2H9zM11 2h2v2h-2z"
);
solid_icon!(PlusIcon, "M7 2h2v5h5v2H9v5H7V9H2V7h5z");
solid_icon!(
    SearchIcon,
    "M4 2h6v2H4zM2 4h2v6H2zM4 10h6v2H4zM10 4h2v6h-2zM11 11h2v4h-2z"
);
solid_icon!(
    DexIcon,
    "M3 1h8v2H3zM2 3h2v10H2zM12 3h2v10h-2zM3 13h8v2H3zM5 5h2v2H5zM9 5h2v2H9zM5 9h2v2H5zM9 9h2v2H9z"
);
solid_icon!(
    CardsIcon,
    "M4 2h7v2H4zM3 4h2v9H3zM11 4h2v9h-2zM4 13h7v2H4zM6 6h4v2H6zM6 9h4v2H6zM12 2h2v4h-2z"
);
solid_icon!(
    ChartIcon,
    "M2 12h2v2H2zM5 9h2v5H5zM8 6h2v8H8zM11 3h2v11h-2zM1 14h14v1H1z"
);
solid_icon!(
    TeamIcon,
    "M6 2h4v2H6zM4 4h2v2H4zM10 4h2v2h-2zM3 6h2v4H3zM11 6h2v4h-2zM4 10h2v2H4zM10 10h2v2h-2zM6 12h4v2H6zM6 6h4v4H6z"
);
solid_icon!(
    AccountIcon,
    "M6 2h4v2H6zM5 4h2v2H5zM9 4h2v2H9zM5 6h6v2H5zM5 8h2v3H5zM9 8h2v3H9zM3 11h3v3H3zM10 11h3v3h-3zM6 12h4v2H6z"
);
solid_icon!(
    MailIcon,
    "M2 3h12v2H2zM2 5h2v2H2zM12 5h2v2h-2zM4 7h2v2H4zM10 7h2v2h-2zM6 9h4v2H6zM2 9h2v4H2zM12 9h2v4h-2zM4 11h8v2H4z"
);

#[component]
pub fn ArrowLeftIcon(#[props(default)] class: String) -> Element {
    let class = pixel_class(&class);
    rsx! {
        svg { view_box: "0 0 16 16", width: "16", height: "16", fill: "none", shape_rendering: "crispEdges", class: "{class}",
            path { d: "M7 2H5v2H3v2H1v4h2v2h2v2h2v-2H5v-2H3V8h2V6h2z", fill: "currentColor" }
            path { d: "M6 7h9v2H6z", fill: "currentColor" }
        }
    }
}

#[component]
pub fn ArrowRightIcon(#[props(default)] class: String) -> Element {
    let class = pixel_class(&class);
    rsx! {
        svg { view_box: "0 0 16 16", width: "16", height: "16", fill: "none", shape_rendering: "crispEdges", class: "{class}",
            path { d: "M9 2h2v2h2v2h2v4h-2v2h-2v2H9v-2h2v-2h2V8h-2V6H9z", fill: "currentColor" }
            path { d: "M1 7h9v2H1z", fill: "currentColor" }
        }
    }
}

#[component]
pub fn ChatIcon(#[props(default)] class: String) -> Element {
    let class = pixel_class(&class);
    rsx! {
        svg { view_box: "0 0 16 16", width: "16", height: "16", fill: "none", shape_rendering: "crispEdges", class: "{class}",
            path { d: "M2 2h12v2H2zM2 4h2v7H2zM12 4h2v7h-2zM2 11h4v2H2zM6 13h2v2H6zM4 11h2v2H4z", fill: "currentColor" }
            path { d: "M5 5h2v2H5zM9 5h2v2H9zM5 8h6v2H5z", fill: "currentColor" }
        }
    }
}

#[component]
pub fn NewsIcon(#[props(default)] class: String) -> Element {
    let class = pixel_class(&class);
    rsx! {
        svg { view_box: "0 0 16 16", width: "16", height: "16", fill: "none", shape_rendering: "crispEdges", class: "{class}",
            path { d: "M2 3h12v10H2z", fill: "none", stroke: "currentColor", stroke_width: "2" }
            path { d: "M4 5h4v2H4zM4 8h8v1H4zM4 10h8v1H4zM10 5h2v2h-2z", fill: "currentColor" }
        }
    }
}
