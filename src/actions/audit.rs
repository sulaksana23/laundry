use laravel::model::create;
use serde_json::Value;

use crate::models::AuditEvent;

/// Catat satu peristiwa audit pada cabang.
pub async fn record(
    branch_id: &str,
    actor_id: &str,
    action: &str,
    entity_type: &str,
    entity_id: &str,
    metadata: Value,
) -> laravel::Result<()> {
    create!(AuditEvent {
        id: laravel::str::uuid(),
        branch_id: branch_id.to_owned(),
        actor_id: actor_id.to_owned(),
        action: action.to_owned(),
        entity_type: entity_type.to_owned(),
        entity_id: entity_id.to_owned(),
        metadata,
    })
    .await?;

    Ok(())
}
