use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::actions::time::{local_date, today_local};
use crate::models::{Customer, InventoryItem, Order, OrderStatus, User};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let branch_id = user.branch_id.clone();
    let today = today_local();

    let orders = Order::query()
        .filter(Order::branch_id.eq(branch_id.clone()))
        .get()
        .await?;

    let active_orders = orders
        .iter()
        .filter(|order| order.status != OrderStatus::Completed && order.status != OrderStatus::Cancelled)
        .count();

    let ready_orders = orders
        .iter()
        .filter(|order| order.status == OrderStatus::Ready)
        .count();

    let today_orders = orders
        .iter()
        .filter(|order| local_date(order.received_at) == today)
        .count();

    let unpaid_orders = orders
        .iter()
        .filter(|order| order.status != OrderStatus::Cancelled && order.paid_amount < order.amount)
        .count();

    // Terlambat: belum selesai/dibatalkan dan jatuh tempo sebelum hari ini.
    let overdue_orders: Vec<serde_json::Value> = orders
        .iter()
        .filter(|order| {
            order.status != OrderStatus::Completed
                && order.status != OrderStatus::Cancelled
                && order.due_at < today
        })
        .take(5)
        .map(|order| {
            serde_json::json!({
                "id": order.id,
                "service_name": order.service_name_snapshot,
                "status": order.status,
                "due_at": order.due_at.to_string(),
            })
        })
        .collect();

    let due_today_orders: Vec<serde_json::Value> = orders
        .iter()
        .filter(|order| {
            order.status != OrderStatus::Completed
                && order.status != OrderStatus::Cancelled
                && order.due_at == today
        })
        .take(5)
        .map(|order| {
            serde_json::json!({
                "id": order.id,
                "service_name": order.service_name_snapshot,
                "status": order.status,
                "due_at": order.due_at.to_string(),
            })
        })
        .collect();

    let customers = Customer::query()
        .filter(Customer::branch_id.eq(branch_id.clone()))
        .count()
        .await?;

    let low_stock_items: Vec<serde_json::Value> = InventoryItem::query()
        .filter(InventoryItem::branch_id.eq(branch_id.clone()))
        .get()
        .await?
        .into_iter()
        .filter(|item| item.quantity.to_f64().unwrap_or(0.0) <= item.min_quantity.to_f64().unwrap_or(0.0))
        .map(|item| {
            serde_json::json!({
                "id": item.id,
                "name": item.name,
                "quantity": item.quantity.to_f64(),
                "min_quantity": item.min_quantity.to_f64(),
                "unit": item.unit,
            })
        })
        .collect();

    let low_stock = low_stock_items.len();

    let recent = Order::query()
        .filter(Order::branch_id.eq(branch_id))
        .order_by(Order::received_at.desc())
        .limit(8)
        .get()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            active_orders,
            ready_orders,
            today_orders,
            unpaid_orders,
            customers,
            low_stock,
            low_stock_items,
            overdue_orders,
            due_today_orders,
            recent,
        },
    ))
}
