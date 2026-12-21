use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::license::{verify_license_key, Verification};
use crate::models::{License, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ActivateLicense {
    #[validate(required, label = "kode aktivasi")]
    pub license_key: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let license = License::query()
        .filter(License::branch_id.eq(user.branch_id))
        .first()
        .await?;

    let status = match &license {
        Some(record) => match verify_license_key(&record.license_key) {
            Verification::Valid(payload) => serde_json::json!({
                "active": true,
                "holderName": payload.name,
                "holderEmail": payload.email,
                "expiresAt": payload.expires_at,
            }),
            Verification::Invalid(reason) => serde_json::json!({ "active": false, "reason": reason }),
        },
        None => serde_json::json!({ "active": false }),
    };

    Ok(inertia::render(
        "Settings/License",
        props! { license, status },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ActivateLicense>,
) -> laravel::Result<Redirect> {
    if !user.is_owner() {
        laravel::abort!(403, "Hanya pemilik yang dapat mengaktifkan lisensi.");
    }

    let key = input.license_key.trim().to_owned();

    let payload = match verify_license_key(&key) {
        Verification::Valid(payload) => payload,
        Verification::Invalid(reason) => invalid!(license_key => reason),
    };

    let expires_at = payload
        .expires_at
        .as_deref()
        .and_then(|value| value.parse::<laravel::time::civil::Date>().ok());

    let existing = License::query()
        .filter(License::branch_id.eq(user.branch_id.clone()))
        .first()
        .await?;

    match existing {
        Some(mut record) => {
            laravel::model::update!(record {
                license_key: key,
                holder_name: payload.name,
                holder_email: payload.email,
                plan: payload.plan,
                expires_at,
            })
            .await?;
        }
        None => {
            create!(License {
                id: laravel::str::uuid(),
                branch_id: user.branch_id.clone(),
                license_key: key,
                holder_name: payload.name,
                holder_email: payload.email,
                plan: payload.plan,
                expires_at,
            })
            .await?;
        }
    }

    crate::actions::audit::record(
        &user.branch_id,
        &user.id,
        "license.activated",
        "branch",
        &user.branch_id,
        serde_json::json!({ "plan": "pro" }),
    )
    .await?;

    inertia::flash("toast", "Lisensi Pro aktif.")?;

    Ok(redirect!(index))
}
