use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::{Customer, InventoryItem, Order, OrderStatus, User};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let branch_id = user.branch_id.clone();

    let active_orders = Order::query()
        .filter(Order::branch_id.eq(branch_id.clone()))
        .filter(Order::status.ne(OrderStatus::Completed))
        .filter(Order::status.ne(OrderStatus::Cancelled))
        .count()
        .await?;

    let ready_orders = Order::query()
        .filter(Order::branch_id.eq(branch_id.clone()))
        .filter(Order::status.eq(OrderStatus::Ready))
        .count()
        .await?;

    let customers = Customer::query()
        .filter(Customer::branch_id.eq(branch_id.clone()))
        .count()
        .await?;

    let low_stock = InventoryItem::query()
        .filter(InventoryItem::branch_id.eq(branch_id.clone()))
        .get()
        .await?
        .into_iter()
        .filter(|item| item.quantity.to_f64().unwrap_or(0.0) <= item.min_quantity.to_f64().unwrap_or(0.0))
        .count();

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
            customers,
            low_stock,
            recent,
        },
    ))
}
