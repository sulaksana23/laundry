use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Branch, User, UserRole};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, min_length(2), max_length(120), label = "nama usaha")]
    pub name: String,
    #[validate(max_length(30), label = "telepon")]
    pub phone: Option<String>,
    #[validate(max_length(120), label = "email")]
    pub email: Option<String>,
    #[validate(max_length(300), label = "alamat")]
    pub address: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreStaff {
    #[validate(required, min_length(2), max_length(100), label = "nama")]
    pub full_name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, password, label = "kata sandi")]
    pub password: Password,
    pub role: UserRole,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let branch = Branch::query()
        .filter(Branch::id.eq(user.branch_id.clone()))
        .first()
        .await?;

    let staff = User::query()
        .filter(User::branch_id.eq(user.branch_id))
        .order_by(User::full_name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Settings/Index",
        props! { branch, staff },
    ))
}

pub async fn update_profile(
    Authenticated(user): Authenticated<User>,
    mut branch: Branch,
    Valid(input): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    if !user.is_owner() {
        laravel::abort!(403, "Hanya pemilik yang dapat mengubah profil usaha.");
    }

    let name = input.name.trim().to_owned();

    update!(branch {
        name,
        phone: input.phone,
        email: input.email,
        address: input.address,
    })
    .await?;

    inertia::flash("toast", "Profil usaha diperbarui.")?;

    Ok(redirect!(index))
}

pub async fn store_staff(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreStaff>,
) -> laravel::Result<Redirect> {
    if !user.is_owner() {
        laravel::abort!(403, "Hanya pemilik yang dapat menambah staf.");
    }

    if input.role == UserRole::Owner {
        laravel::validation::invalid!(role => "Peran pemilik tidak dapat dibuat dari sini.");
    }

    create!(User {
        id: laravel::str::uuid().to_string(),
        branch_id: user.branch_id.clone(),
        full_name: input.full_name.trim().to_owned(),
        email: input.email,
        password: input.password,
        remember_token: None::<laravel::auth::RememberToken>,
        role: input.role,
        is_active: true,
        session_version: 0,
    })
    .await?;

    inertia::flash("toast", "Staf berhasil ditambahkan.")?;

    Ok(redirect!(index))
}
