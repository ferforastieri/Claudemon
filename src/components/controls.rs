use std::rc::Rc;

use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Default)]
pub enum ButtonKind {
    Primary,
    #[default]
    Secondary,
    Ghost,
    Danger,
    Icon,
}

impl ButtonKind {
    fn class(self) -> &'static str {
        match self {
            Self::Primary => "ui-button-primary",
            Self::Secondary => "ui-button-secondary",
            Self::Ghost => "ui-button-ghost",
            Self::Danger => "ui-button-danger",
            Self::Icon => "ui-button-icon",
        }
    }
}

#[component]
pub fn Button(
    #[props(default)] kind: ButtonKind,
    #[props(default)] class: String,
    #[props(default)] button_type: String,
    #[props(default)] disabled: bool,
    #[props(default)] aria_label: String,
    #[props(default)] form: String,
    #[props(default)] onclick: EventHandler<MouseEvent>,
    children: Element,
) -> Element {
    let class = format!("ui-control ui-button {} {class}", kind.class());
    let button_type = if button_type.is_empty() { "button" } else { &button_type };
    rsx! {
        button {
            r#type: "{button_type}",
            class: "{class}",
            disabled,
            aria_label: (!aria_label.is_empty()).then_some(aria_label),
            form: (!form.is_empty()).then_some(form),
            onclick: move |event| onclick.call(event),
            {children}
        }
    }
}

#[component]
pub fn Input(
    #[props(default)] class: String,
    #[props(default)] input_type: String,
    #[props(default)] id: String,
    #[props(default)] name: String,
    #[props(default)] value: String,
    #[props(default)] placeholder: String,
    #[props(default)] autocomplete: String,
    #[props(default)] maxlength: String,
    #[props(default)] required: bool,
    #[props(default)] readonly: bool,
    #[props(default)] disabled: bool,
    #[props(default)] aria_invalid: bool,
    #[props(default)] aria_describedby: String,
    #[props(default)] oninput: EventHandler<String>,
    #[props(default)] onkeydown: EventHandler<KeyboardEvent>,
) -> Element {
    let class = format!("ui-control ui-input {class}");
    let input_type = if input_type.is_empty() { "text" } else { &input_type };
    let mut mounted = use_signal(|| None::<Rc<MountedData>>);
    rsx! {
        input {
            onmounted: move |event| mounted.set(Some(event.data())),
            onfocus: move |_| {
                if let Some(field) = mounted() {
                    crate::keyboard::focus_field(field);
                }
            },
            onblur: move |_| crate::keyboard::blur_field(),
            id: (!id.is_empty()).then_some(id),
            class: "{class}",
            r#type: "{input_type}",
            name: (!name.is_empty()).then_some(name),
            value: "{value}",
            placeholder: (!placeholder.is_empty()).then_some(placeholder),
            autocomplete: (!autocomplete.is_empty()).then_some(autocomplete),
            maxlength: (!maxlength.is_empty()).then_some(maxlength),
            required,
            readonly,
            disabled,
            aria_invalid: aria_invalid.then_some("true"),
            aria_describedby: (!aria_describedby.is_empty()).then_some(aria_describedby),
            oninput: move |event| oninput.call(event.value()),
            onkeydown: move |event| onkeydown.call(event),
        }
    }
}

#[component]
pub fn Select(
    #[props(default)] class: String,
    #[props(default)] id: String,
    #[props(default)] value: String,
    onchange: EventHandler<String>,
    children: Element,
) -> Element {
    let class = format!("ui-control ui-select {class}");
    let mut mounted = use_signal(|| None::<Rc<MountedData>>);
    rsx! {
        select {
            onmounted: move |event| mounted.set(Some(event.data())),
            onfocus: move |_| {
                if let Some(field) = mounted() {
                    crate::keyboard::focus_field(field);
                }
            },
            onblur: move |_| crate::keyboard::blur_field(),
            id: (!id.is_empty()).then_some(id),
            class: "{class}",
            value: "{value}",
            onchange: move |event| onchange.call(event.value()),
            {children}
        }
    }
}

#[component]
pub fn Textarea(
    #[props(default)] class: String,
    #[props(default)] id: String,
    #[props(default)] value: String,
    #[props(default)] rows: String,
    #[props(default)] placeholder: String,
    #[props(default)] required: bool,
    #[props(default)] oninput: EventHandler<String>,
) -> Element {
    let class = format!("ui-control ui-textarea {class}");
    let mut mounted = use_signal(|| None::<Rc<MountedData>>);
    rsx! {
        textarea {
            onmounted: move |event| mounted.set(Some(event.data())),
            onfocus: move |_| {
                if let Some(field) = mounted() {
                    crate::keyboard::focus_field(field);
                }
            },
            onblur: move |_| crate::keyboard::blur_field(),
            id: (!id.is_empty()).then_some(id),
            class: "{class}",
            rows: (!rows.is_empty()).then_some(rows),
            placeholder: (!placeholder.is_empty()).then_some(placeholder),
            required,
            value: "{value}",
            oninput: move |event| oninput.call(event.value()),
        }
    }
}

/// Raw input with the same mobile keyboard reveal behavior as [`Input`].
#[component]
pub fn FocusInput(#[props(extends = input, extends = GlobalAttributes)] attributes: Vec<Attribute>) -> Element {
    let mut mounted = use_signal(|| None::<Rc<MountedData>>);
    rsx! {
        input {
            onmounted: move |event| mounted.set(Some(event.data())),
            onfocus: move |_| {
                if let Some(field) = mounted() {
                    crate::keyboard::focus_field(field);
                }
            },
            onblur: move |_| crate::keyboard::blur_field(),
            ..attributes,
        }
    }
}
