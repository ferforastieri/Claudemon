use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

thread_local! {
    static ACTIVE_FIELD: RefCell<Option<Rc<MountedData>>> = const { RefCell::new(None) };
}

fn reveal(field: Rc<MountedData>) {
    spawn(async move {
        let _ = field
            .scroll_to_with_options(ScrollToOptions {
                behavior: ScrollBehavior::Instant,
                vertical: ScrollLogicalPosition::Center,
                horizontal: ScrollLogicalPosition::Nearest,
            })
            .await;
    });
}

/// Keeps the focused field centered in the visible area before the mobile
/// keyboard opens, and remembers it so a later viewport resize can re-center it.
pub fn focus_field(field: Rc<MountedData>) {
    ACTIVE_FIELD.with(|active| *active.borrow_mut() = Some(field.clone()));
    reveal(field);
}

pub fn blur_field() {
    ACTIVE_FIELD.with(|active| *active.borrow_mut() = None);
}

pub fn reveal_active_field() {
    ACTIVE_FIELD.with(|active| {
        if let Some(field) = active.borrow().as_ref().cloned() {
            reveal(field);
        }
    });
}

/// Web: react to the virtual keyboard resizing/panning the visual viewport.
/// Android native: react to window shrink/resize caused by the IME.
pub fn use_keyboard_reveal() {
    #[cfg(feature = "web")]
    {
        use_effect(|| {
            let script = r#"
                (() => {
                    if (window.__zikenKeyboardReveal) return;
                    window.__zikenKeyboardReveal = true;
                    const selector = 'input:not([type=file]):not([type=checkbox]):not([type=radio]), textarea, select';
                    const keepVisible = () => {
                        const el = document.activeElement;
                        if (!el || !el.matches(selector)) return;
                        const vv = window.visualViewport;
                        const top = vv ? vv.offsetTop : 0;
                        const height = vv ? vv.height : window.innerHeight;
                        const bottom = top + height;
                        const rect = el.getBoundingClientRect();
                        const margin = 14;
                        if (rect.top < top + margin || rect.bottom > bottom - margin) {
                            requestAnimationFrame(() => {
                                el.scrollIntoView({ block: 'center', inline: 'nearest', behavior: 'instant' });
                            });
                        }
                    };
                    document.addEventListener('focusin', (event) => {
                        const el = event.target;
                        if (!(el instanceof HTMLElement) || !el.matches(selector)) return;
                        requestAnimationFrame(() => {
                            el.scrollIntoView({ block: 'center', inline: 'nearest', behavior: 'instant' });
                        });
                    });
                    if (window.visualViewport) {
                        window.visualViewport.addEventListener('resize', () => requestAnimationFrame(keepVisible));
                        window.visualViewport.addEventListener('scroll', () => requestAnimationFrame(keepVisible));
                    }
                    window.addEventListener('orientationchange', () => requestAnimationFrame(keepVisible));
                })();
            "#;
            let _ = document::eval(script);
        });
    }

    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    {
        use dioxus::native::use_window_event;
        use dioxus::native::winit::event::WindowEvent;

        use_window_event(move |event, _| {
            if matches!(
                event,
                WindowEvent::SurfaceResized(_) | WindowEvent::ScaleFactorChanged { .. } | WindowEvent::Focused(true)
            ) {
                reveal_active_field();
            }
        });
    }
}
