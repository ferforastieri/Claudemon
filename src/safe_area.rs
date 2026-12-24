#[cfg(target_os = "android")]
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

#[cfg(not(target_os = "android"))]
pub type SafeAreaSignal = dioxus::prelude::Signal<SafeArea>;

#[cfg(target_os = "android")]
pub type SafeAreaSignal = dioxus::prelude::Signal<SafeArea, dioxus::prelude::SyncStorage>;

#[cfg(not(target_os = "android"))]
pub fn use_safe_area() -> SafeAreaSignal {
    dioxus::prelude::use_signal(SafeArea::default)
}

#[cfg(target_os = "android")]
pub fn use_safe_area() -> SafeAreaSignal {
    use dioxus::native::use_window_event;
    use dioxus::native::winit::event::WindowEvent;

    let mut safe_area = use_signal_sync(|| measure_android_safe_area().unwrap_or_default());

    // Re-measure only when the window changes (rotation, cutout or system bars),
    // instead of waking a polling thread while the app is idle.
    use_window_event(move |event, _| {
        let changed = matches!(
            event,
            WindowEvent::SurfaceResized(_) | WindowEvent::ScaleFactorChanged { .. } | WindowEvent::Focused(true)
        );
        if !changed {
            return;
        }
        if let Some(next) = measure_android_safe_area()
            && next != (safe_area)()
        {
            safe_area.set(next);
        }
    });

    safe_area
}

/// Android draws the NativeActivity behind the system bars; winit does not forward
/// the window insets, so measure the content rectangle against the native window.
#[cfg(target_os = "android")]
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
