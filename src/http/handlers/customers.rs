use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Customer, User};

#[laravel::query]
#[derive(serde::Serialize)]
pub struct CustomerFilters {
    pub search: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCustomer {
    #[validate(required, min_length(2), max_length(120), label = "nama")]
    pub name: String,
    #[validate(required, min_length(8), max_length(30), label = "nomor telepon")]
    pub phone: String,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<CustomerFilters>,
) -> laravel::Result<Page> {
    let search = filters.search.as_deref().map(|term| {
        db::any([
            Customer::name.contains(term),
            Customer::phone.contains(term),
        ])
    });

    let customers = Customer::query()
        .filter(Customer::branch_id.eq(user.branch_id.clone()))
        .filter(search)
        .order_by(Customer::name.asc())
        .paginate(20)
        .await?
        .appends(&filters);

    Ok(inertia::render(
        "Customers/Index",
        props! { customers, filters },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreCustomer>,
) -> laravel::Result<Redirect> {
    let phone = input.phone.trim().to_owned();

    let exists = Customer::query()
        .filter(Customer::branch_id.eq(user.branch_id.clone()))
        .filter(Customer::phone.eq(phone.clone()))
        .exists()
        .await?;

    if exists {
        laravel::validation::invalid!(phone => "Nomor telepon sudah terdaftar di cabang ini.");
    }

    create!(Customer {
        id: laravel::str::uuid(),
        branch_id: user.branch_id.clone(),
        name: input.name.trim().to_owned(),
        phone,
    })
    .await?;

    inertia::flash("toast", "Pelanggan berhasil ditambahkan.")?;

    Ok(redirect!(index))
}
