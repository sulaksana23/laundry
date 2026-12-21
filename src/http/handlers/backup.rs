use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct RestoreBackup {
    #[validate(required, label = "isi backup")]
    pub backup: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render("Settings/Backup", props! { branch_id => user.branch_id }))
}

pub async fn export(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    if !user.is_owner() {
        laravel::abort!(403, "Hanya pemilik yang dapat mengunduh backup.");
    }

    let backup = crate::actions::backup::build_branch_backup(&user.branch_id).await?;
    let body = serde_json::to_string_pretty(&backup).unwrap_or_else(|_| "{}".to_owned());

    Ok(Response::new(body)
        .with_header("Content-Type", "application/json; charset=utf-8")
        .with_header(
            "Content-Disposition",
            "attachment; filename=\"laundryos-backup.json\"",
        ))
}

pub async fn restore(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<RestoreBackup>,
) -> laravel::Result<Redirect> {
    if !user.is_owner() {
        laravel::abort!(403, "Hanya pemilik yang dapat memulihkan backup.");
    }

    let backup: serde_json::Value = match serde_json::from_str(&input.backup) {
        Ok(value) => value,
        Err(_) => invalid!(backup => "Berkas backup bukan JSON yang valid."),
    };

    if backup.get("kind").and_then(|v| v.as_str()) != Some("laundryos-branch-backup") {
        invalid!(backup => "Berkas ini bukan backup LaundryOS.");
    }

    let restored = crate::actions::backup::restore_branch_backup(&user.branch_id, &backup).await?;

    crate::actions::audit::record(
        &user.branch_id,
        &user.id,
        "backup.restored",
        "branch",
        &user.branch_id,
        serde_json::json!({ "rows": restored }),
    )
    .await?;

    inertia::flash("toast", format!("Backup dipulihkan: {restored} baris."))?;

    Ok(redirect!(index))
}
