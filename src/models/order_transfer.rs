use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "laundry_order_transfers")]
pub struct OrderTransfer {
    #[key]
    pub id: Uuid,
    pub order_id: String,
    pub from_branch_id: String,
    pub to_branch_id: String,
    pub actor_id: String,
    #[default]
    pub note: String,
    #[default]
    pub created_at: Timestamp,
}
