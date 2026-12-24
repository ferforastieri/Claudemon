use std::sync::{Mutex, OnceLock};

static PENDING_FRONT: OnceLock<Mutex<Option<String>>> = OnceLock::new();

fn pending() -> &'static Mutex<Option<String>> {
    PENDING_FRONT.get_or_init(|| Mutex::new(None))
}

pub fn set_pending_front(data_url: String) {
    if let Ok(mut slot) = pending().lock() {
        *slot = Some(data_url);
    }
}

pub fn take_pending_front() -> Option<String> {
    pending().lock().ok().and_then(|mut slot| slot.take())
}

pub fn has_pending_front() -> bool {
    pending().lock().map(|slot| slot.is_some()).unwrap_or(false)
}
