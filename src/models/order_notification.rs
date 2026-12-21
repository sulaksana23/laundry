use laravel::prelude::*;
use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum NotificationKind {
    #[default]
    ReadyForPickup,
    StatusUpdate,
    Custom,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum NotificationStatus {
    #[default]
    Queued,
    Sent,
    Failed,
}

#[model(table = "laundry_order_notifications")]
pub struct OrderNotification {
    #[key]
    pub id: Uuid,
    pub branch_id: String,
    pub order_id: String,
    #[default]
    pub channel: String,
    pub kind: NotificationKind,
    #[default]
    pub status: NotificationStatus,
    pub recipient_phone: String,
    pub message: String,
    pub actor_id: Option<String>,
    pub sent_at: Option<Timestamp>,
    #[default]
    pub created_at: Timestamp,
}
