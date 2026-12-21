use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::Order;

#[laravel::input]
#[validate(anyone)]
pub struct TrackForm {
    pub order_id: String,
}

pub async fn show() -> Page {
    inertia::render("Lacak", props! { order => None::<Order> })
}

pub async fn track(Valid(form): Valid<TrackForm>) -> laravel::Result<Page> {
    let order = Order::query()
        .filter(Order::id.eq(form.order_id.trim().to_owned()))
        .first()
        .await?;

    Ok(inertia::render(
        "Lacak",
        props! { order, searched => form.order_id },
    ))
}
