use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Branch, User, UserBranchAccess, UserRole};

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

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateStaff {
    pub role: UserRole,
    #[serde(default)]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SwitchBranch {
    #[validate(required, label = "cabang")]
    pub branch_id: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let branch = Branch::query()
        .filter(Branch::id.eq(user.branch_id.clone()))
        .first()
        .await?;

    let staff = User::query()
        .filter(User::branch_id.eq(user.branch_id.clone()))
        .order_by(User::full_name.asc())
        .get()
        .await?;

    // Cabang yang boleh diakses akun ini: cabang utama + akses tambahan.
    let access = UserBranchAccess::query()
        .filter(UserBranchAccess::user_id.eq(user.id.clone()))
        .get()
        .await?;

    let mut branch_ids: Vec<String> = vec![user.branch_id.clone()];
    for entry in access {
        if !branch_ids.contains(&entry.branch_id) {
            branch_ids.push(entry.branch_id);
        }
    }

    let mut branches: Vec<serde_json::Value> = Vec::new();
    for id in branch_ids {
        if let Some(item) = Branch::query().filter(Branch::id.eq(id.clone())).first().await? {
            branches.push(serde_json::json!({
                "id": item.id,
                "name": item.name,
                "active": item.id == user.branch_id,
            }));
        }
    }

    Ok(inertia::render(
        "Settings/Index",
        props! { branch, staff, branches },
    ))
}

/// Pindah cabang aktif: cabang tujuan harus terdaftar sebagai akses akun ini.
pub async fn switch_branch(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<SwitchBranch>,
) -> laravel::Result<Redirect> {
    if input.branch_id == user.branch_id {
        return Ok(redirect!(index));
    }

    let allowed = UserBranchAccess::query()
        .filter(UserBranchAccess::user_id.eq(user.id.clone()))
        .filter(UserBranchAccess::branch_id.eq(input.branch_id.clone()))
        .exists()
        .await?;

    if !allowed {
        inertia::flash("error", "Anda tidak memiliki akses ke cabang tersebut.")?;
        return Ok(redirect!(index));
    }

    laravel::model::update!(user { branch_id: input.branch_id.clone() }).await?;

    inertia::flash("toast", "Cabang aktif diganti.")?;

    Ok(redirect!(crate::http::handlers::dashboard::show, ()))
}

/// Ubah peran atau aktif/nonaktifkan staf.
pub async fn update_staff(
    Authenticated(user): Authenticated<User>,
    mut staff: User,
    Valid(input): Valid<UpdateStaff>,
) -> laravel::Result<Redirect> {
    if !user.is_owner() {
        laravel::abort!(403, "Hanya pemilik yang dapat mengubah staf.");
    }

    if staff.branch_id != user.branch_id {
        laravel::abort!(404);
    }

    if staff.id == user.id {
        inertia::flash("error", "Tidak dapat mengubah akun sendiri.")?;
        return Ok(redirect!(index));
    }

    if input.role == UserRole::Owner {
        laravel::validation::invalid!(role => "Peran pemilik tidak dapat diberikan dari sini.");
    }

    laravel::model::update!(staff {
        role: input.role,
        is_active: input.is_active,
    })
    .await?;

    crate::actions::audit::record(
        &user.branch_id,
        &user.id,
        "staff.updated",
        "user",
        &staff.id,
        serde_json::json!({ "role": input.role, "is_active": input.is_active }),
    )
    .await?;

    inertia::flash("toast", "Data staf diperbarui.")?;

    Ok(redirect!(index))
}

/// Beri akses cabang tambahan ke staf berdasarkan email.
pub async fn grant_branch_access(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SwitchBranch>,
) -> laravel::Result<Redirect> {
    if !user.is_owner() {
        laravel::abort!(403, "Hanya pemilik yang dapat mengatur akses cabang.");
    }

    let exists = UserBranchAccess::query()
        .filter(UserBranchAccess::user_id.eq(user.id.clone()))
        .filter(UserBranchAccess::branch_id.eq(input.branch_id.clone()))
        .exists()
        .await?;

    if !exists {
        create!(UserBranchAccess {
            user_id: user.id.clone(),
            branch_id: input.branch_id,
        })
        .await?;
    }

    inertia::flash("toast", "Akses cabang ditambahkan.")?;

    Ok(redirect!(index))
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
