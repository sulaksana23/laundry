use laravel::prelude::*;
use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MovementType {
    #[default]
    Opening,
    Purchase,
    Adjustment,
    Usage,
}

impl MovementType {
    pub fn label(self) -> &'static str {
        match self {
            Self::Opening => "Saldo awal",
            Self::Purchase => "Pembelian",
            Self::Adjustment => "Penyesuaian",
            Self::Usage => "Pemakaian",
        }
    }
}

#[model(table = "laundry_inventory_movements")]
pub struct InventoryMovement {
    #[key]
    pub id: Uuid,
    pub branch_id: String,
    pub item_id: Uuid,
    pub movement_type: MovementType,
    pub quantity_delta: Decimal,
    pub note: String,
    pub actor_id: String,
    pub cost_amount: Option<i64>,
    pub order_id: Option<String>,
    #[default]
    pub created_at: Timestamp,
}
