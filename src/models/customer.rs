use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "laundry_customers")]
pub struct Customer {
    #[key]
    pub id: Uuid,
    pub branch_id: String,
    pub name: String,
    pub phone: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
