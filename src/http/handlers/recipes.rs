use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;

use crate::models::{InventoryItem, OrderStatus, Service, ServiceInventoryRecipe, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreRecipe {
    #[validate(required, label = "layanan")]
    pub service_id: String,
    #[validate(required, label = "bahan")]
    pub item_id: laravel::str::Uuid,
    pub consume_at_status: OrderStatus,
    #[validate(required, label = "jumlah per satuan")]
    pub quantity_per_service_unit: Decimal,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let recipes = ServiceInventoryRecipe::query()
        .filter(ServiceInventoryRecipe::branch_id.eq(user.branch_id.clone()))
        .order_by(ServiceInventoryRecipe::created_at.desc())
        .get()
        .await?;

    let services = Service::query()
        .filter(Service::branch_id.eq(user.branch_id.clone()))
        .order_by(Service::name.asc())
        .get()
        .await?;

    let items = InventoryItem::query()
        .filter(InventoryItem::branch_id.eq(user.branch_id))
        .order_by(InventoryItem::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Recipes/Index",
        props! { recipes, services, items },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreRecipe>,
) -> laravel::Result<Redirect> {
    if !user.is_owner() {
        laravel::abort!(403, "Hanya pemilik yang dapat mengatur resep persediaan.");
    }

    if input.quantity_per_service_unit.to_f64().unwrap_or(0.0) <= 0.0 {
        laravel::validation::invalid!(quantity_per_service_unit => "Jumlah per satuan harus lebih dari 0.");
    }

    let service_id = input.service_id.clone();

    create!(ServiceInventoryRecipe {
        id: laravel::str::uuid(),
        branch_id: user.branch_id.clone(),
        service_id: input.service_id,
        item_id: input.item_id,
        consume_at_status: input.consume_at_status,
        quantity_per_service_unit: input.quantity_per_service_unit,
        actor_id: user.id.clone(),
    })
    .await?;

    crate::actions::audit::record(
        &user.branch_id,
        &user.id,
        "recipe.created",
        "service_inventory_recipe",
        "-",
        serde_json::json!({ "service_id": service_id }),
    )
    .await?;

    inertia::flash("toast", "Resep persediaan ditambahkan.")?;

    Ok(redirect!(index))
}
