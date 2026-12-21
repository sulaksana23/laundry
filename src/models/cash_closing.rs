use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

#[model(table = "laundry_cash_closings")]
pub struct CashClosing {
    #[key]
    pub id: Uuid,
    pub branch_id: String,
    pub closing_date: Date,
    pub expected_amount: i64,
    pub counted_amount: i64,
    pub note: Option<String>,
    pub closed_by: Option<String>,
    #[default]
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
