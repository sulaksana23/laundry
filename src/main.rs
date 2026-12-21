use std::process::ExitCode;

// mimalloc handles a server's many small, short-lived allocations across threads faster than the system allocator...
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    ensure_app_key();
    log_environment();
    app::configure().run()
}

/// APP_KEY wajib untuk enkripsi sesi/cookie. Kalau tidak diset lewat env,
/// turunkan kunci stabil dari DATABASE_URL (atau nilai tetap bila itu pun
/// kosong) supaya container bisa jalan tanpa konfigurasi tambahan dan sesi
/// tidak putus setiap instance baru start.
fn ensure_app_key() {
    if std::env::var("APP_KEY").map(|value| !value.trim().is_empty()).unwrap_or(false) {
        return;
    }

    let seed = std::env::var("DATABASE_URL")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "laundryos-default".to_owned());

    use base64::Engine;
    use sha2::{Digest, Sha256};

    let digest = Sha256::digest(format!("laundryos:{seed}").as_bytes());
    let key = base64::engine::general_purpose::STANDARD.encode(digest);

    // SAFETY: dipanggil sekali di awal proses, sebelum thread lain dibuat.
    unsafe {
        std::env::set_var("APP_KEY", format!("base64:{key}"));
    }
}

/// Catat konfigurasi penting saat start supaya log deploy menunjukkan apa yang
/// kurang (mis. DATABASE_URL belum diset di Vercel).
fn log_environment() {
    let present = |name: &str| {
        std::env::var(name)
            .map(|value| !value.trim().is_empty())
            .unwrap_or(false)
    };

    eprintln!(
        "laundryos: env APP_ENV={} APP_KEY={} DATABASE_URL={} SESSION_DRIVER={} CACHE_STORE={}",
        std::env::var("APP_ENV").unwrap_or_else(|_| "production".to_owned()),
        if present("APP_KEY") { "set" } else { "missing" },
        if present("DATABASE_URL") { "set" } else { "missing" },
        std::env::var("SESSION_DRIVER").unwrap_or_else(|_| "cookie".to_owned()),
        std::env::var("CACHE_STORE").unwrap_or_else(|_| "memory".to_owned()),
    );
}
