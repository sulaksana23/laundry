use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::OrderStatus;

#[model(table = "laundry_service_inventory_recipes")]
pub struct ServiceInventoryRecipe {
    #[key]
    pub id: Uuid,
    pub branch_id: String,
    pub service_id: String,
    pub item_id: Uuid,
    pub consume_at_status: OrderStatus,
    pub quantity_per_service_unit: Decimal,
    pub actor_id: String,
    #[default]
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
