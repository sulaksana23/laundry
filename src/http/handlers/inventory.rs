use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;

use crate::models::{InventoryItem, InventoryMovement, MovementType, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreItem {
    #[validate(required, min_length(2), max_length(120), label = "nama bahan")]
    pub name: String,
    #[validate(required, max_length(60), label = "kategori")]
    pub category: String,
    #[validate(required, max_length(30), label = "satuan")]
    pub unit: String,
    #[serde(default)]
    pub quantity: Decimal,
    #[serde(default)]
    pub min_quantity: Decimal,
    #[serde(default)]
    pub unit_price: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RecordMovement {
    pub movement_type: MovementType,
    #[validate(required, label = "jumlah")]
    pub quantity_delta: Decimal,
    #[validate(required, min_length(3), max_length(300), label = "catatan")]
    pub note: String,
    pub cost_amount: Option<i64>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let items = InventoryItem::query()
        .filter(InventoryItem::branch_id.eq(user.branch_id.clone()))
        .order_by(InventoryItem::name.asc())
        .get()
        .await?;

    let movements = InventoryMovement::query()
        .filter(InventoryMovement::branch_id.eq(user.branch_id))
        .order_by(InventoryMovement::created_at.desc())
        .limit(50)
        .get()
        .await?;

    Ok(inertia::render(
        "Inventory/Index",
        props! { items, movements },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreItem>,
) -> laravel::Result<Redirect> {
    let opening_quantity = input.quantity.clone();

    let item = create!(InventoryItem {
        id: laravel::str::uuid(),
        branch_id: user.branch_id.clone(),
        name: input.name.trim().to_owned(),
        category: input.category,
        unit: input.unit,
        quantity: input.quantity,
        min_quantity: input.min_quantity,
        unit_price: input.unit_price,
        cost_basis_confirmed: input.unit_price > 0,
    })
    .await?;

    if opening_quantity.to_f64().unwrap_or(0.0) != 0.0 {
        create!(InventoryMovement {
            id: laravel::str::uuid(),
            branch_id: user.branch_id.clone(),
            item_id: item.id,
            movement_type: MovementType::Opening,
            quantity_delta: opening_quantity,
            note: "Saldo awal".to_owned(),
            actor_id: user.id.clone(),
            cost_amount: None::<i64>,
            order_id: None::<String>,
        })
        .await?;
    }

    inertia::flash("toast", "Bahan berhasil ditambahkan.")?;

    Ok(redirect!(index))
}

pub async fn record_movement(
    Authenticated(user): Authenticated<User>,
    mut item: InventoryItem,
    Valid(input): Valid<RecordMovement>,
) -> laravel::Result<Redirect> {
    if item.branch_id != user.branch_id {
        laravel::abort!(404);
    }

    let current = item.quantity.to_f64().unwrap_or(0.0);
    let delta = input.quantity_delta.to_f64().unwrap_or(0.0);
    let next = current + delta;

    if next < 0.0 {
        laravel::validation::invalid!(quantity_delta => "Stok tidak boleh menjadi negatif.");
    }

    let quantity = Decimal::from(next as i64);
    update!(item { quantity }).await?;

    create!(InventoryMovement {
        id: laravel::str::uuid(),
        branch_id: user.branch_id.clone(),
        item_id: item.id,
        movement_type: input.movement_type,
        quantity_delta: input.quantity_delta,
        note: input.note,
        actor_id: user.id.clone(),
        cost_amount: input.cost_amount,
        order_id: None::<String>,
    })
    .await?;

    inertia::flash("toast", "Mutasi stok tercatat.")?;

    Ok(redirect!(index))
}
