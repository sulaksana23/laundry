use laravel::prelude::*;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    #[default]
    Owner,
    Cashier,
    Operator,
}

impl UserRole {
    pub fn label(self) -> &'static str {
        match self {
            Self::Owner => "Pemilik",
            Self::Cashier => "Kasir",
            Self::Operator => "Operator",
        }
    }
}

#[model(table = "laundry_users")]
#[derive(Authenticatable)]
pub struct User {
    #[key]
    pub id: String,
    pub branch_id: String,
    pub full_name: String,
    pub email: String,
    #[column("password_hash")]
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub role: UserRole,
    #[default]
    pub is_active: bool,
    #[default]
    pub session_version: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn is_owner(&self) -> bool {
        self.role == UserRole::Owner
    }
}
