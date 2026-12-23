#[cfg(all(target_os = "android", feature = "native"))]
use dioxus::prelude::*;

/// Safe-area insets in CSS pixels (dp on Android), excluding system bars and cutouts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SafeArea {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

impl SafeArea {
    pub fn css_variables(self) -> String {
        format!(
            "--safe-top:{}px;--safe-right:{}px;--safe-bottom:{}px;--safe-left:{}px;",
            self.top, self.right, self.bottom, self.left
        )
    }
}

#[cfg(not(all(target_os = "android", feature = "native")))]
pub type SafeAreaSignal = dioxus::prelude::Signal<SafeArea>;

#[cfg(all(target_os = "android", feature = "native"))]
pub type SafeAreaSignal = dioxus::prelude::Signal<SafeArea, dioxus::prelude::SyncStorage>;

#[cfg(not(all(target_os = "android", feature = "native")))]
pub fn use_safe_area() -> SafeAreaSignal {
    dioxus::prelude::use_signal(SafeArea::default)
}

#[cfg(all(target_os = "android", feature = "native"))]
pub fn use_safe_area() -> SafeAreaSignal {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    static TRACKER_STARTED: AtomicBool = AtomicBool::new(false);

    let mut safe_area = use_signal_sync(|| measure_android_safe_area().unwrap_or_default());

    use_hook(move || {
        if TRACKER_STARTED.swap(true, Ordering::SeqCst) {
            return;
        }
        let mut last = (safe_area)();
        std::thread::spawn(move || {
            let mut interval = Duration::from_millis(120);
            loop {
                std::thread::sleep(interval);
                match measure_android_safe_area() {
                    Some(next) => {
                        interval = Duration::from_millis(250);
                        if next != last {
                            last = next;
                            safe_area.set(next);
                        }
                    }
                    None => interval = Duration::from_millis(1000),
                }
            }
        });
    });

    safe_area
}

/// Android draws the NativeActivity behind the system bars; winit does not forward
/// the window insets, so measure the content rectangle against the native window.
#[cfg(all(target_os = "android", feature = "native"))]
fn measure_android_safe_area() -> Option<SafeArea> {
    let app = dioxus::native::current_android_app();
    let window = app.native_window()?;
    let width = window.width() as f64;
    let height = window.height() as f64;
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    let scale = app.config().density().unwrap_or(160).max(1) as f64 / 160.0;
    let rect = app.content_rect();
    if rect.right <= rect.left || rect.bottom <= rect.top {
        return None;
    }
    Some(SafeArea {
        top: rect.top.max(0) as f64 / scale,
        right: (width - rect.right as f64).max(0.0) / scale,
        bottom: (height - rect.bottom as f64).max(0.0) / scale,
        left: rect.left.max(0) as f64 / scale,
    })
}
