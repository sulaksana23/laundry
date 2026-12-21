use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::OrderStatus;

#[model(table = "laundry_order_status_history")]
pub struct OrderStatusHistory {
    #[key]
    pub id: Uuid,
    pub branch_id: String,
    pub order_id: String,
    pub previous_status: Option<OrderStatus>,
    pub next_status: OrderStatus,
    pub actor_id: String,
    #[default]
    pub changed_at: Timestamp,
}
