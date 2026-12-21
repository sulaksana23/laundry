use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "laundry_user_branch_access")]
pub struct UserBranchAccess {
    #[key]
    pub user_id: String,
    pub branch_id: String,
    #[default]
    pub created_at: Timestamp,
}
