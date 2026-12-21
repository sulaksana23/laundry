use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

#[model(table = "laundry_audit_events")]
pub struct AuditEvent {
    #[key]
    pub id: Uuid,
    pub branch_id: String,
    pub actor_id: String,
    pub action: String,
    pub entity_type: String,
    pub entity_id: String,
    #[default]
    pub metadata: Value,
    #[default]
    pub created_at: Timestamp,
}
