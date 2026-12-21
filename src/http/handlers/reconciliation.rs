use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use sha2::{Digest, Sha256};

use crate::actions::reconciliation::parse_reconciliation_csv;
use crate::models::{
    Payment, ReconciliationImport, ReconciliationRow, ReconciliationStatus, User,
};

#[laravel::input]
#[validate(authenticated)]
pub struct ImportStatement {
    #[validate(required, label = "isi CSV")]
    pub csv: String,
    #[serde(default)]
    pub file_name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct MatchRow {
    #[validate(required, label = "pembayaran")]
    pub payment_id: laravel::str::Uuid,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let rows = ReconciliationRow::query()
        .filter(ReconciliationRow::branch_id.eq(user.branch_id.clone()))
        .order_by(ReconciliationRow::created_at.desc())
        .limit(100)
        .get()
        .await?;

    let imports = ReconciliationImport::query()
        .filter(ReconciliationImport::branch_id.eq(user.branch_id))
        .order_by(ReconciliationImport::created_at.desc())
        .limit(20)
        .get()
        .await?;

    Ok(inertia::render(
        "Reconciliation/Index",
        props! { rows, imports },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ImportStatement>,
) -> laravel::Result<Redirect> {
    let parsed = match parse_reconciliation_csv(&input.csv) {
        Ok(result) => result,
        Err(message) => invalid!(csv => message),
    };

    let file_hash = format!("{:x}", Sha256::digest(input.csv.as_bytes()));

    let duplicate = ReconciliationImport::query()
        .filter(ReconciliationImport::branch_id.eq(user.branch_id.clone()))
        .filter(ReconciliationImport::file_hash.eq(file_hash.clone()))
        .exists()
        .await?;

    if duplicate {
        inertia::flash("error", "Berkas ini sudah pernah diimpor untuk cabang ini.")?;
        return Ok(redirect!(index));
    }

    let import_id = laravel::str::uuid();
    let file_name = if input.file_name.trim().is_empty() {
        "mutasi.csv".to_owned()
    } else {
        input.file_name.chars().take(120).collect::<String>()
    };

    create!(ReconciliationImport {
        id: import_id,
        branch_id: user.branch_id.clone(),
        file_hash,
        file_name: file_name.clone(),
        actor_id: user.id.clone(),
        row_count: parsed.rows.len() as i32,
    })
    .await?;

    for row in &parsed.rows {
        let transaction_at = match row.transaction_local.parse::<laravel::time::Timestamp>() {
            Ok(value) => value,
            Err(_) => continue,
        };

        create!(ReconciliationRow {
            id: laravel::str::uuid(),
            branch_id: user.branch_id.clone(),
            import_id,
            line_number: row.line_number as i32,
            transaction_at,
            amount: row.amount,
            method: row.method,
            reference: row.reference.clone(),
            description: row.description.clone(),
            status: ReconciliationStatus::Pending,
            matched_payment_id: None::<laravel::str::Uuid>,
        })
        .await?;
    }

    crate::actions::audit::record(
        &user.branch_id,
        &user.id,
        "finance.reconciliation_imported",
        "reconciliation_import",
        &import_id.to_string(),
        serde_json::json!({ "rows": parsed.rows.len(), "skipped_rows": parsed.skipped_rows, "file_name": file_name }),
    )
    .await?;

    inertia::flash(
        "toast",
        format!(
            "Mutasi diimpor: {} baris, {} baris dilewati.",
            parsed.rows.len(),
            parsed.skipped_rows
        ),
    )?;

    Ok(redirect!(index))
}

pub async fn match_row(
    Authenticated(user): Authenticated<User>,
    mut row: ReconciliationRow,
    Valid(input): Valid<MatchRow>,
) -> laravel::Result<Redirect> {
    if row.branch_id != user.branch_id {
        laravel::abort!(404);
    }

    if row.status != ReconciliationStatus::Pending {
        inertia::flash("error", "Baris ini sudah diproses.")?;
        return Ok(redirect!(index));
    }

    let payment = Payment::query()
        .filter(Payment::id.eq(input.payment_id))
        .filter(Payment::branch_id.eq(user.branch_id.clone()))
        .first()
        .await?;

    let Some(payment) = payment else {
        inertia::flash("error", "Pembayaran tidak ditemukan di cabang ini.")?;
        return Ok(redirect!(index));
    };

    if payment.amount != row.amount || payment.method != row.method {
        inertia::flash("error", "Nominal atau metode pembayaran tidak cocok dengan mutasi.")?;
        return Ok(redirect!(index));
    }

    let already_used = ReconciliationRow::query()
        .filter(ReconciliationRow::matched_payment_id.eq(input.payment_id))
        .filter(ReconciliationRow::status.eq(ReconciliationStatus::Matched))
        .exists()
        .await?;

    if already_used {
        inertia::flash("error", "Pembayaran ini sudah dipasangkan dengan mutasi lain.")?;
        return Ok(redirect!(index));
    }

    update!(row {
        status: ReconciliationStatus::Matched,
        matched_payment_id: Some(input.payment_id),
    })
    .await?;

    crate::actions::audit::record(
        &user.branch_id,
        &user.id,
        "finance.reconciliation_matched",
        "reconciliation_row",
        &row.id.to_string(),
        serde_json::json!({ "payment_id": input.payment_id }),
    )
    .await?;

    inertia::flash("toast", "Mutasi dicocokkan dengan pembayaran.")?;

    Ok(redirect!(index))
}

pub async fn ignore_row(
    Authenticated(user): Authenticated<User>,
    mut row: ReconciliationRow,
) -> laravel::Result<Redirect> {
    if row.branch_id != user.branch_id {
        laravel::abort!(404);
    }

    if row.status != ReconciliationStatus::Pending {
        inertia::flash("error", "Baris ini sudah diproses.")?;
        return Ok(redirect!(index));
    }

    update!(row { status: ReconciliationStatus::Ignored }).await?;

    crate::actions::audit::record(
        &user.branch_id,
        &user.id,
        "finance.reconciliation_ignored",
        "reconciliation_row",
        &row.id.to_string(),
        serde_json::json!({}),
    )
    .await?;

    inertia::flash("toast", "Mutasi diabaikan.")?;

    Ok(redirect!(index))
}
