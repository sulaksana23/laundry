use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "laundry_inventory_items")]
pub struct InventoryItem {
    #[key]
    pub id: Uuid,
    pub branch_id: String,
    pub name: String,
    pub category: String,
    pub unit: String,
    #[default]
    pub quantity: Decimal,
    #[default]
    pub min_quantity: Decimal,
    #[default]
    pub unit_price: i64,
    #[default]
    pub cost_basis_confirmed: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
