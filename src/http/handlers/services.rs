use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Service, ServiceUnit, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreService {
    #[validate(required, min_length(2), max_length(100), label = "nama layanan")]
    pub name: String,
    #[serde(default)]
    #[validate(max_length(240), label = "deskripsi")]
    pub description: String,
    pub unit: ServiceUnit,
    #[validate(required, label = "harga")]
    pub price_per_unit: i64,
    #[serde(default = "default_duration")]
    pub duration_minutes: i32,
    #[serde(default = "default_active")]
    pub is_active: bool,
}

fn default_duration() -> i32 {
    2880
}

fn default_active() -> bool {
    true
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let services = Service::query()
        .filter(Service::branch_id.eq(user.branch_id))
        .order_by(Service::name.asc())
        .get()
        .await?;

    Ok(inertia::render("Services/Index", props! { services }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreService>,
) -> laravel::Result<Redirect> {
    if input.price_per_unit < 0 {
        laravel::validation::invalid!(price_per_unit => "Harga tidak boleh negatif.");
    }

    if input.duration_minutes < 1 || input.duration_minutes > 43200 {
        laravel::validation::invalid!(duration_minutes => "Durasi harus antara 1 dan 43200 menit.");
    }

    create!(Service {
        id: format!("svc-{}", laravel::str::uuid().simple()),
        branch_id: user.branch_id.clone(),
        name: input.name.trim().to_owned(),
        description: input.description,
        unit: input.unit,
        price_per_unit: input.price_per_unit,
        duration_minutes: input.duration_minutes,
        is_active: input.is_active,
    })
    .await?;

    inertia::flash("toast", "Layanan berhasil ditambahkan.")?;

    Ok(redirect!(index))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut service: Service,
    Valid(input): Valid<StoreService>,
) -> laravel::Result<Redirect> {
    if service.branch_id != user.branch_id {
        laravel::abort!(404);
    }

    let name = input.name.trim().to_owned();

    update!(service {
        name,
        description: input.description,
        unit: input.unit,
        price_per_unit: input.price_per_unit,
        duration_minutes: input.duration_minutes,
        is_active: input.is_active,
    })
    .await?;

    inertia::flash("toast", "Layanan berhasil diperbarui.")?;

    Ok(redirect!(index))
}
