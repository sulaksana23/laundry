use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{AuditEvent, User};

#[laravel::query]
#[derive(serde::Serialize)]
pub struct AuditFilters {
    pub search: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<AuditFilters>,
) -> laravel::Result<Page> {
    let search = filters.search.as_deref().map(|term| {
        laravel::db::any([
            AuditEvent::action.contains(term),
            AuditEvent::entity_type.contains(term),
            AuditEvent::entity_id.contains(term),
        ])
    });

    let events = AuditEvent::query()
        .filter(AuditEvent::branch_id.eq(user.branch_id.clone()))
        .filter(search)
        .order_by(AuditEvent::created_at.desc())
        .paginate(30)
        .await?
        .appends(&filters);

    Ok(inertia::render(
        "Audit/Index",
        props! { events, filters },
    ))
}
