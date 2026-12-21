use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "laundry_branches")]
pub struct Branch {
    #[key]
    pub id: String,
    pub name: String,
    #[default]
    pub timezone: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    #[default]
    pub created_at: Timestamp,
}
