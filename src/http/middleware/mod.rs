mod handle_inertia_requests;

use laravel::auth::Authenticated;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

use crate::models::User;

/// Hanya pemilik yang boleh mengubah pengaturan usaha dan staf.
#[middleware]
pub async fn ensure_owner(
    Authenticated(user): Authenticated<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if !user.is_owner() {
        laravel::abort!(403, "Hanya pemilik yang dapat mengakses bagian ini.");
    }

    Ok(next.run(request).await)
}
