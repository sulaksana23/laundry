use laravel::prelude::*;
use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::PaymentMethod;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReconciliationStatus {
    #[default]
    Pending,
    Matched,
    Ignored,
}

#[model(table = "laundry_reconciliation_rows")]
pub struct ReconciliationRow {
    #[key]
    pub id: Uuid,
    pub branch_id: String,
    pub import_id: Uuid,
    pub line_number: i32,
    pub transaction_at: Timestamp,
    pub amount: i64,
    pub method: PaymentMethod,
    #[default]
    pub reference: String,
    #[default]
    pub description: String,
    #[default]
    pub status: ReconciliationStatus,
    pub matched_payment_id: Option<Uuid>,
    #[default]
    pub created_at: Timestamp,
}
