use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::dashboard;
use crate::models::{User, UserRole};

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("auth/Login", props! {})
}

pub fn login_limit() -> Limit {
    Limit::per_minute(5)
}

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let key = format!("login:{}|{}", login.email, login.request().ip());

    if rate_limit::check(&key, login_limit()).await?.is_err() {
        invalid!(email => "Terlalu banyak percobaan masuk. Coba lagi dalam satu menit.");
    }

    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        rate_limit::hit(&key, login_limit()).await?;
        invalid!(email => "Email atau kata sandi salah.");
    };

    rate_limit::clear(&key).await?;

    if !user.is_active {
        invalid!(email => "Akun ini sudah dinonaktifkan.");
    }

    auth.login(&user).remember(login.remember).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/login"))
}

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(100), label = "nama")]
    full_name: String,
    #[validate(required, max_length(100), label = "nama usaha")]
    branch_name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[validate(required, password, confirmed, label = "kata sandi")]
    password: Password,
}

pub async fn register_create() -> Page {
    inertia::render("auth/Register", props! {})
}

pub async fn register_store(
    auth: Auth<User>,
    Valid(input): Valid<Register>,
) -> laravel::Result<Redirect> {
    let branch_id = laravel::str::uuid().to_string();
    let user_id = laravel::str::uuid().to_string();

    laravel::model::create!(crate::models::Branch {
        id: branch_id.clone(),
        name: input.branch_name,
        timezone: "Asia/Makassar".to_owned(),
        phone: None::<String>,
        email: None::<String>,
        address: None::<String>,
    })
    .await?;

    let user = laravel::model::create!(User {
        id: user_id,
        branch_id,
        full_name: input.full_name,
        email: input.email,
        password: input.password,
        remember_token: None::<laravel::auth::RememberToken>,
        role: UserRole::Owner,
        is_active: true,
        session_version: 0,
    })
    .await?;

    auth.login(&user).await?;

    Ok(Redirect::to("/"))
}
