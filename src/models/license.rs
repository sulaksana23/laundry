use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

#[model(table = "laundry_licenses")]
pub struct License {
    #[key]
    pub id: Uuid,
    pub branch_id: String,
    pub license_key: String,
    pub holder_name: String,
    pub holder_email: Option<String>,
    #[default]
    pub plan: String,
    pub expires_at: Option<Date>,
    #[default]
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
