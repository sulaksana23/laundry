use std::process::ExitCode;

// mimalloc handles a server's many small, short-lived allocations across threads faster than the system allocator...
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    ensure_app_key();
    app::configure().run()
}

/// APP_KEY wajib untuk enkripsi sesi/cookie. Kalau tidak diset lewat env,
/// turunkan kunci stabil dari DATABASE_URL supaya container bisa jalan tanpa
/// konfigurasi tambahan dan sesi tidak putus tiap instance baru start.
fn ensure_app_key() {
    if std::env::var("APP_KEY").map(|value| !value.trim().is_empty()).unwrap_or(false) {
        return;
    }

    let Some(database_url) = std::env::var("DATABASE_URL").ok().filter(|value| !value.is_empty()) else {
        return;
    };

    use base64::Engine;
    use sha2::{Digest, Sha256};

    let digest = Sha256::digest(format!("laundryos:{database_url}").as_bytes());
    let key = base64::engine::general_purpose::STANDARD.encode(digest);

    // SAFETY: dipanggil sekali di awal proses, sebelum thread lain dibuat.
    unsafe {
        std::env::set_var("APP_KEY", format!("base64:{key}"));
    }
}
