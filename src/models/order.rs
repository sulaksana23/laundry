use laravel::prelude::*;
use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    #[default]
    Received,
    Washing,
    Drying,
    Ironing,
    Ready,
    Completed,
    Cancelled,
}

impl OrderStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Received => "Diterima",
            Self::Washing => "Dicuci",
            Self::Drying => "Dikeringkan",
            Self::Ironing => "Disetrika",
            Self::Ready => "Siap diambil",
            Self::Completed => "Selesai",
            Self::Cancelled => "Dibatalkan",
        }
    }

    /// Status berikutnya yang sah dalam alur kerja.
    pub fn next(self) -> Option<OrderStatus> {
        match self {
            Self::Received => Some(Self::Washing),
            Self::Washing => Some(Self::Drying),
            Self::Drying => Some(Self::Ironing),
            Self::Ironing => Some(Self::Ready),
            Self::Ready => Some(Self::Completed),
            Self::Completed | Self::Cancelled => None,
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Cancelled)
    }
}

/// Transisi status hanya maju satu tahap; selesai dan dibatalkan tidak bisa dilanjutkan.
pub fn can_transition(from: OrderStatus, to: OrderStatus) -> bool {
    from.next() == Some(to)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderUnit {
    #[default]
    Kg,
    Pcs,
    Pasang,
}

impl OrderUnit {
    pub fn label(self) -> &'static str {
        match self {
            Self::Kg => "kg",
            Self::Pcs => "pcs",
            Self::Pasang => "pasang",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    #[default]
    Unpaid,
    Partial,
    Paid,
}

impl PaymentStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unpaid => "Belum bayar",
            Self::Partial => "Sebagian",
            Self::Paid => "Lunas",
        }
    }
}

#[model(table = "laundry_orders")]
pub struct Order {
    #[key]
    pub id: String,
    pub branch_id: String,
    pub customer_id: Uuid,
    pub service_id: String,
    pub service_name_snapshot: String,
    pub weight_kg: Decimal,
    pub quantity: Decimal,
    pub unit: OrderUnit,
    pub unit_price_snapshot: i64,
    pub amount: i64,
    #[default]
    pub paid_amount: i64,
    #[default]
    pub express_fee: i64,
    #[default]
    pub delivery_fee: i64,
    #[default]
    pub discount_amount: i64,
    #[default]
    pub internal_note: String,
    pub status: OrderStatus,
    pub due_at: Date,
    #[default]
    pub received_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Order {
    /// Total tagihan: jumlah × harga snapshot + biaya express + biaya antar − diskon.
    pub fn total(quantity: Decimal, unit_price: i64, express_fee: i64, delivery_fee: i64, discount_amount: i64) -> i64 {
        let subtotal = quantity
            .to_f64()
            .map(|q| (q * unit_price as f64).round() as i64)
            .unwrap_or(0);

        subtotal + express_fee + delivery_fee - discount_amount
    }

    /// Diskon tidak boleh melebihi subtotal ditambah biaya tambahan.
    pub fn discount_allowed(quantity: Decimal, unit_price: i64, express_fee: i64, delivery_fee: i64, discount: i64) -> bool {
        let subtotal = quantity
            .to_f64()
            .map(|q| (q * unit_price as f64).round() as i64)
            .unwrap_or(0);

        discount >= 0 && discount <= subtotal + express_fee + delivery_fee
    }

    pub fn payment_status(&self) -> PaymentStatus {
        payment_status_for(self.paid_amount, self.amount)
    }
}

/// Status pembayaran dihitung dari jumlah yang sudah dibayar terhadap total tagihan.
pub fn payment_status_for(paid_amount: i64, amount: i64) -> PaymentStatus {
    if paid_amount <= 0 {
        PaymentStatus::Unpaid
    } else if paid_amount < amount {
        PaymentStatus::Partial
    } else {
        PaymentStatus::Paid
    }
}
