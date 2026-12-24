#[cfg(target_os = "android")]
mod imp {
    use std::sync::{Mutex, OnceLock};

    static PENDING: OnceLock<Mutex<Option<Result<String, String>>>> = OnceLock::new();

    fn pending() -> &'static Mutex<Option<Result<String, String>>> {
        PENDING.get_or_init(|| Mutex::new(None))
    }

    fn store(result: Result<String, String>) {
        if let Ok(mut slot) = pending().lock() {
            *slot = Some(result);
        }
    }

    pub fn request_pick() -> Result<(), String> {
        use jni::JavaVM;
        use jni::objects::JObject;

        let app = dioxus::native::current_android_app();
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }
            .map_err(|error| format!("Falha ao acessar JNI: {error}"))?;
        let mut env = vm
            .attach_current_thread()
            .map_err(|error| format!("Falha ao anexar thread JNI: {error}"))?;
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
        env.call_method(&activity, "openImagePicker", "()V", &[])
            .map_err(|error| format!("Falha ao abrir seletor de imagens: {error}"))?;
        Ok(())
    }

    pub fn take_result() -> Option<Result<String, String>> {
        pending().lock().ok().and_then(|mut slot| slot.take())
    }

    pub fn use_photo_result(mut on_result: impl FnMut(Result<String, String>) + 'static) {
        use dioxus::native::use_window_event;
        // Draining on any window event also catches the picker result if the
        // Kotlin callback lands just after the focus/resume event on return.
        use_window_event(move |_, _| {
            if let Some(result) = take_result() {
                on_result(result);
            }
        });
    }

    #[allow(non_snake_case)]
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_dev_dioxus_main_MainActivity_nativeOnImagePicked<'local>(
        mut env: jni::JNIEnv<'local>,
        _this: jni::objects::JObject<'local>,
        data: jni::objects::JString<'local>,
    ) {
        let base64: String = env.get_string(&data).map(|value| value.into()).unwrap_or_default();
        if base64.trim().is_empty() {
            store(Err("A imagem escolhida está vazia.".to_string()));
        } else {
            store(Ok(format!("data:image/jpeg;base64,{base64}")));
        }
    }

    #[allow(non_snake_case)]
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_dev_dioxus_main_MainActivity_nativeOnImagePickError<'local>(
        mut env: jni::JNIEnv<'local>,
        _this: jni::objects::JObject<'local>,
        message: jni::objects::JString<'local>,
    ) {
        let message: String = env
            .get_string(&message)
            .map(|value| value.into())
            .unwrap_or_else(|_| "Não foi possível escolher a imagem.".to_string());
        store(Err(message));
    }
}

#[cfg(target_os = "android")]
pub use imp::{request_pick, use_photo_result};

#[cfg(not(target_os = "android"))]
pub fn use_photo_result(_on_result: impl FnMut(Result<String, String>) + 'static) {}
