use laravel::prelude::*;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ServiceUnit {
    #[default]
    Kg,
    Pcs,
    Pasang,
}

impl ServiceUnit {
    pub fn label(self) -> &'static str {
        match self {
            Self::Kg => "kg",
            Self::Pcs => "pcs",
            Self::Pasang => "pasang",
        }
    }
}

#[model(table = "laundry_services")]
pub struct Service {
    #[key]
    pub id: String,
    pub branch_id: String,
    pub name: String,
    #[default]
    pub description: String,
    pub unit: ServiceUnit,
    pub price_per_unit: i64,
    #[default]
    pub duration_minutes: i32,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
