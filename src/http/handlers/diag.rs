use laravel::db;
use laravel::prelude::*;
use serde_json::json;

/// Halaman diagnostik publik: menunjukkan konfigurasi env dan status database
/// tanpa perlu membuka log deployment.
pub async fn show() -> Json<serde_json::Value> {
    let env_set = |name: &str| {
        std::env::var(name)
            .map(|value| !value.trim().is_empty())
            .unwrap_or(false)
    };

    let database_url = std::env::var("DATABASE_URL").unwrap_or_default();
    // Tampilkan hanya host dan nama database, bukan kredensial.
    let database_host = database_url
        .split('@')
        .nth(1)
        .and_then(|rest| rest.split('/').next())
        .map(|host| host.to_owned());

    let mut connected = false;
    let mut error: Option<String> = None;
    let mut sessions_table = false;
    let mut orders_table = false;

    match db::query!("select 1 as ok").select().await {
        Ok(_) => {
            connected = true;

            if let Ok(rows) = db::query!(
                "select to_regclass('public.sessions') is not null as sessions, to_regclass('public.laundry_orders') is not null as orders"
            )
            .select()
            .await
            {
                if let Some(row) = rows.first() {
                    sessions_table = row.try_get::<bool>("sessions").unwrap_or(false);
                    orders_table = row.try_get::<bool>("orders").unwrap_or(false);
                }
            }
        }
        Err(failure) => {
            error = Some(failure.to_string().chars().take(300).collect());
        }
    }

    Json(json!({
        "app_env": std::env::var("APP_ENV").unwrap_or_else(|_| "production".to_owned()),
        "app_key_set": env_set("APP_KEY"),
        "database_url_set": env_set("DATABASE_URL"),
        "database_host": database_host,
        "database_connected": connected,
        "database_error": error,
        "sessions_table_exists": sessions_table,
        "orders_table_exists": orders_table,
        "session_driver": std::env::var("SESSION_DRIVER").unwrap_or_else(|_| "cookie".to_owned()),
        "server_port": std::env::var("SERVER_PORT").unwrap_or_else(|_| "8000".to_owned()),
    }))
}
