use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // Host yang dipercaya: host dari APP_URL plus domain Vercel
            // (*.vercel.app). Tanpa ini, request ke domain *.vercel.app ditolak
            // 400 oleh TrustHosts karena APP_URL tidak menunjuk ke domain itu.
            middleware.trust_hosts(trusted_hosts());

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

/// Daftar host yang boleh melayani request: host APP_URL, localhost, dan
/// domain Vercel (termasuk preview deployment).
fn trusted_hosts() -> Vec<String> {
    let mut hosts = vec![
        "localhost".to_owned(),
        "127.0.0.1".to_owned(),
        "*.vercel.app".to_owned(),
    ];

    if let Ok(app_url) = std::env::var("APP_URL") {
        let without_scheme = app_url
            .split("://")
            .nth(1)
            .unwrap_or(&app_url)
            .trim_end_matches('/');

        if let Some(host) = without_scheme.split('/').next() {
            let host = host.split(':').next().unwrap_or(host);
            if !host.is_empty() && !hosts.iter().any(|existing| existing == host) {
                hosts.push(host.to_owned());
            }
        }
    }

    hosts
}
