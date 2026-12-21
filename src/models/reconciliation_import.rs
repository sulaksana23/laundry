use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "laundry_reconciliation_imports")]
pub struct ReconciliationImport {
    #[key]
    pub id: Uuid,
    pub branch_id: String,
    pub file_hash: String,
    pub file_name: String,
    pub actor_id: String,
    pub row_count: i32,
    #[default]
    pub created_at: Timestamp,
}
