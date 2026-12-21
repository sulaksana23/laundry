use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::PaymentMethod;

#[model(table = "laundry_order_refunds")]
pub struct OrderRefund {
    #[key]
    pub id: Uuid,
    pub branch_id: String,
    pub order_id: String,
    pub amount: i64,
    pub reason: String,
    pub method: PaymentMethod,
    pub actor_id: String,
    #[default]
    pub created_at: Timestamp,
}
