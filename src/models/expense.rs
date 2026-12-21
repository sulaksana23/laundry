use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::PaymentMethod;

#[model(table = "laundry_expenses")]
pub struct Expense {
    #[key]
    pub id: Uuid,
    pub branch_id: String,
    pub description: String,
    pub category: String,
    pub amount: i64,
    pub method: PaymentMethod,
    pub incurred_at: Date,
    #[default]
    pub created_at: Timestamp,
}
