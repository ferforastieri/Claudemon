use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

#[cfg(mobile)]
use tauri::WindowEvent;
use tauri::{
    Url,
    utils::config::{FrontendDist, WebviewUrl},
    webview::{NewWindowResponse, WebviewWindowBuilder},
};
use tauri_plugin_opener::OpenerExt;

const RECOVERY_HTML: &str = include_str!("recovery.html");

fn portal_url(app: &tauri::AppHandle) -> Option<Url> {
    match &app.config().build.frontend_dist {
        Some(FrontendDist::Url(url)) => Some(url.clone()),
        _ => None,
    }
}

fn is_local(url: &Url) -> bool {
    matches!(url.scheme(), "data" | "about" | "tauri")
        || url.host_str() == Some("tauri.localhost")
        || (cfg!(debug_assertions) && matches!(url.host_str(), Some("localhost") | Some("127.0.0.1")))
}

fn is_same_portal(url: &Url, portal: &Url) -> bool {
    url.scheme() == portal.scheme()
        && url.host_str() == portal.host_str()
        && url.port_or_known_default() == portal.port_or_known_default()
}

fn is_reachable(url: &Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    let port = url.port_or_known_default().unwrap_or(443);
    let Ok(addresses) = (host, port).to_socket_addrs() else {
        return false;
    };
    addresses
        .into_iter()
        .any(|address| TcpStream::connect_timeout(&address, Duration::from_secs(3)).is_ok())
}

fn open_external(app: &tauri::AppHandle, url: &Url) {
    if matches!(url.scheme(), "http" | "https" | "mailto" | "tel") {
        let _ = app.opener().open_url(url.as_str(), None::<&str>);
    }
}

fn recovery_url(portal: &Url) -> Url {
    let portal = serde_json::to_string(portal.as_str()).expect("portal URL is serializable");
    let html = RECOVERY_HTML.replace("{{PORTAL}}", &portal);
    Url::parse(&format!("data:text/html;charset=utf-8,{}", urlencoding::encode(&html)))
        .expect("recovery page is a valid data URL")
}

fn offline_script(portal: &Url) -> String {
    let portal = serde_json::to_string(portal.as_str()).expect("portal URL is serializable");
    format!(
        r#"(function () {{
  if (window.top !== window) return;
  const portal = {portal};
  const id = 'claudemon-offline';
  function clear() {{ document.getElementById(id)?.remove(); }}
  function show() {{
    if (document.getElementById(id)) return;
    const box = document.createElement('div');
    box.id = id;
    box.setAttribute('role', 'alert');
    box.style.cssText = 'position:fixed;inset:0;z-index:2147483647;display:grid;place-items:center;padding:24px;background:#020617;color:#e2e8f0;font-family:ui-sans-serif,system-ui,sans-serif;';
    box.innerHTML = '<div style="width:min(100%,28rem);border:1px solid #334155;border-radius:16px;padding:24px;background:#0f172a;"><h1 style="margin:0 0 12px;font-size:1.35rem;">Sem conexão</h1><p style="margin:0 0 16px;line-height:1.55;color:#cbd5e1;">O Claudemon perdeu a conexão. Verifique sua rede e tente novamente.</p><button type="button" style="width:100%;min-height:48px;border:0;border-radius:10px;background:#34d399;color:#022c22;font:inherit;font-weight:700;">Tentar novamente</button></div>';
    const button = box.querySelector('button');
    button?.addEventListener('click', function () {{ clear(); window.location.assign(portal); }});
    document.documentElement.appendChild(box);
  }}
  window.addEventListener('offline', show);
  window.addEventListener('online', clear);
  if (!navigator.onLine) show();
}})();"#
    )
}

fn configure_window(app: &mut tauri::App) -> tauri::Result<()> {
    let Some(config) = app.config().app.windows.first().cloned() else {
        return Ok(());
    };
    let portal = if cfg!(dev) { None } else { portal_url(app.handle()) };
    let recover = portal.as_ref().is_some_and(|url| !is_local(url) && !is_reachable(url));

    let mut window_config = config;
    if recover {
        let portal = portal.as_ref().expect("portal URL exists when recovering");
        window_config.url = WebviewUrl::External(recovery_url(portal));
    }

    let mut builder = WebviewWindowBuilder::from_config(app.handle(), &window_config)?;
    if let Some(portal) = &portal {
        builder = builder.initialization_script(offline_script(portal));
    }

    let navigation_app = app.handle().clone();
    let navigation_portal = portal.clone();
    builder = builder.on_navigation(move |url| {
        if is_local(url)
            || navigation_portal
                .as_ref()
                .is_some_and(|portal| is_same_portal(url, portal))
        {
            return true;
        }
        open_external(&navigation_app, url);
        false
    });

    let new_window_app = app.handle().clone();
    builder = builder.on_new_window(move |url, _features| {
        open_external(&new_window_app, &url);
        NewWindowResponse::Deny
    });

    let window = builder.build()?;

    #[cfg(not(mobile))]
    let _ = &window;

    #[cfg(mobile)]
    {
        let window_clone = window.clone();
        window.on_window_event(move |event| {
            let WindowEvent::CloseRequested { api, .. } = event else {
                return;
            };
            let Ok(url) = window_clone.url() else {
                return;
            };
            if is_local(&url) || url.path() == "/" {
                return;
            }
            api.prevent_close();
            let _ = window_clone.eval("if (history.length > 1) { history.back(); } else { location.assign('/'); }");
        });
    }

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            configure_window(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
