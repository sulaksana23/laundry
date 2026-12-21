use laravel::prelude::*;
use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    #[default]
    Cash,
    Transfer,
    Qris,
    Other,
}

impl PaymentMethod {
    pub fn label(self) -> &'static str {
        match self {
            Self::Cash => "Tunai",
            Self::Transfer => "Transfer",
            Self::Qris => "QRIS",
            Self::Other => "Lainnya",
        }
    }
}

#[model(table = "laundry_payments")]
pub struct Payment {
    #[key]
    pub id: Uuid,
    pub branch_id: String,
    pub order_id: String,
    pub amount: i64,
    pub method: PaymentMethod,
    pub actor_id: String,
    #[default]
    pub received_at: Timestamp,
}
