fn main() {
    println!("cargo:rerun-if-env-changed=CLAUDEMON_PORTAL_URL");
    println!("cargo:rerun-if-env-changed=CLAUDEMON_API_URL");
    let api_url = std::env::var("CLAUDEMON_API_URL")
        .or_else(|_| std::env::var("CLAUDEMON_PORTAL_URL"))
        .unwrap_or_else(|_| "http://10.0.2.2:8000".to_string());
    println!("cargo:rustc-env=CLAUDEMON_API_URL={api_url}");
}
