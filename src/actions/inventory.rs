use laravel::model::create;
use laravel::model::update;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{
    InventoryItem, InventoryMovement, MovementType, Order, OrderStatus, ServiceInventoryRecipe,
};

/// Kebutuhan bahan untuk satu tahap pesanan, dibulatkan ke atas ke 0,001 satuan.
pub fn required_quantity(per_unit: &Decimal, order_quantity: &Decimal) -> Decimal {
    let raw = per_unit.clone() * order_quantity.clone();
    // ceil ke 0,001: kalikan 1000, bulatkan ke atas, bagi lagi.
    let scaled = raw * Decimal::from(1000);
    let rounded = scaled.round(0);
    // round(0) bisa turun; untuk ke atas kita tambahkan 1 bila ada pecahan.
    let ceiled = if scaled > rounded.clone() {
        rounded + Decimal::from(1)
    } else {
        rounded
    };

    ceiled / Decimal::from(1000)
}

/// Apakah stok cukup untuk seluruh resep pada tahap ini.
pub async fn can_consume(
    branch_id: &str,
    service_id: &str,
    status: OrderStatus,
    order_quantity: &Decimal,
) -> laravel::Result<bool> {
    let recipes = ServiceInventoryRecipe::query()
        .filter(ServiceInventoryRecipe::branch_id.eq(branch_id.to_owned()))
        .filter(ServiceInventoryRecipe::service_id.eq(service_id.to_owned()))
        .filter(ServiceInventoryRecipe::consume_at_status.eq(status))
        .get()
        .await?;

    for recipe in recipes {
        let Some(item) = InventoryItem::query()
            .filter(InventoryItem::id.eq(recipe.item_id))
            .filter(InventoryItem::branch_id.eq(branch_id.to_owned()))
            .first()
            .await?
        else {
            return Ok(false);
        };

        let needed = required_quantity(&recipe.quantity_per_service_unit, order_quantity);
        if item.quantity < needed {
            return Ok(false);
        }
    }

    Ok(true)
}

/// Kurangi stok dan catat mutasi pemakaian untuk satu tahap pesanan.
pub async fn consume_for_status(
    branch_id: &str,
    actor_id: &str,
    order: &Order,
    status: OrderStatus,
) -> laravel::Result<usize> {
    let recipes = ServiceInventoryRecipe::query()
        .filter(ServiceInventoryRecipe::branch_id.eq(branch_id.to_owned()))
        .filter(ServiceInventoryRecipe::service_id.eq(order.service_id.clone()))
        .filter(ServiceInventoryRecipe::consume_at_status.eq(status))
        .get()
        .await?;

    let mut consumed = 0;

    for recipe in recipes {
        let Some(mut item) = InventoryItem::query()
            .filter(InventoryItem::id.eq(recipe.item_id))
            .filter(InventoryItem::branch_id.eq(branch_id.to_owned()))
            .first()
            .await?
        else {
            continue;
        };

        let needed = required_quantity(&recipe.quantity_per_service_unit, &order.quantity);
        let remaining = item.quantity.clone() - needed.clone();

        update!(item { quantity: remaining }).await?;

        let needed_f64 = needed.to_f64().unwrap_or(0.0);
        let cost_amount = if item.cost_basis_confirmed {
            Some((needed_f64 * item.unit_price as f64).round() as i64)
        } else {
            None
        };

        create!(InventoryMovement {
            id: laravel::str::uuid(),
            branch_id: branch_id.to_owned(),
            item_id: item.id,
            movement_type: MovementType::Usage,
            quantity_delta: Decimal::from(0) - needed.clone(),
            note: format!(
                "Pemakaian otomatis · pesanan {} · tahap {}",
                order.id,
                status.label()
            ),
            actor_id: actor_id.to_owned(),
            cost_amount,
            order_id: Some(order.id.clone()),
        })
        .await?;

        crate::actions::audit::record(
            branch_id,
            actor_id,
            "inventory.auto_used",
            "inventory_item",
            &item.id.to_string(),
            json!({ "order_id": order.id, "status": status, "quantity_delta": needed_f64 }),
        )
        .await?;

        consumed += 1;
    }

    Ok(consumed)
}
