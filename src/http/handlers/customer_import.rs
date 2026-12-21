use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::csv::{csv_cell, parse_csv};
use crate::models::{Customer, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ImportCustomers {
    #[validate(required, label = "isi CSV")]
    pub csv: String,
}

const NAME_HEADERS: [&str; 3] = ["nama", "name", "nama pelanggan"];
const PHONE_HEADERS: [&str; 5] = ["no_hp", "no hp", "telepon", "phone", "nomor telepon"];

fn find_header(headers: &[String], aliases: &[&str]) -> Option<usize> {
    headers
        .iter()
        .position(|header| aliases.contains(&header.as_str()))
}

fn normalize_phone(raw: &str) -> String {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if let Some(rest) = digits.strip_prefix("62") {
        format!("0{rest}")
    } else if digits.starts_with('0') {
        digits
    } else if digits.is_empty() {
        String::new()
    } else {
        format!("0{digits}")
    }
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let customers = Customer::query()
        .filter(Customer::branch_id.eq(user.branch_id))
        .order_by(Customer::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Customers/Import",
        props! { customers },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ImportCustomers>,
) -> laravel::Result<Redirect> {
    let parsed = parse_csv(&input.csv);

    let name_col = find_header(&parsed.headers, &NAME_HEADERS);
    let phone_col = find_header(&parsed.headers, &PHONE_HEADERS);

    if name_col.is_none() || phone_col.is_none() {
        invalid!(csv => "Kolom wajib tidak ditemukan: nama, no_hp.");
    }

    let mut inserted = 0usize;
    let mut skipped = 0usize;
    let mut errors: Vec<String> = Vec::new();
    let mut seen_phones: Vec<String> = Vec::new();

    for (index, cells) in parsed.rows.iter().enumerate() {
        let row = index + 2;
        let name = cells
            .get(name_col.unwrap())
            .map(|value| value.trim().to_owned())
            .unwrap_or_default();
        let raw_phone = cells
            .get(phone_col.unwrap())
            .map(|value| value.trim().to_owned())
            .unwrap_or_default();

        if name.chars().count() < 2 || name.chars().count() > 100 {
            errors.push(format!("Baris {row}: nama harus 2–100 karakter."));
            continue;
        }

        let digits: String = raw_phone.chars().filter(|c| c.is_ascii_digit()).collect();
        if !(8..=15).contains(&digits.len()) {
            errors.push(format!("Baris {row}: nomor HP tidak valid."));
            continue;
        }

        let phone = normalize_phone(&raw_phone);

        if seen_phones.contains(&phone) {
            skipped += 1;
            continue;
        }
        seen_phones.push(phone.clone());

        let exists = Customer::query()
            .filter(Customer::branch_id.eq(user.branch_id.clone()))
            .filter(Customer::phone.eq(phone.clone()))
            .exists()
            .await?;

        if exists {
            skipped += 1;
            continue;
        }

        create!(Customer {
            id: laravel::str::uuid(),
            branch_id: user.branch_id.clone(),
            name,
            phone,
        })
        .await?;

        inserted += 1;
    }

    crate::actions::audit::record(
        &user.branch_id,
        &user.id,
        "customer.imported",
        "customer_batch",
        "csv",
        serde_json::json!({ "inserted": inserted, "skipped": skipped, "errors": errors.len() }),
    )
    .await?;

    inertia::flash(
        "toast",
        format!(
            "Impor pelanggan selesai: {} tersimpan, {} dilewati, {} baris bermasalah.",
            inserted,
            skipped,
            errors.len()
        ),
    )?;

    Ok(redirect!(index))
}

pub async fn export(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let customers = Customer::query()
        .filter(Customer::branch_id.eq(user.branch_id))
        .order_by(Customer::name.asc())
        .get()
        .await?;

    let mut out = String::from("nama,no_hp\n");

    for customer in customers {
        out.push_str(&format!(
            "{},{}\n",
            csv_cell(&customer.name, false),
            csv_cell(&customer.phone, false)
        ));
    }

    Ok(Response::new(out)
        .with_header("Content-Type", "text/csv; charset=utf-8")
        .with_header("Content-Disposition", "attachment; filename=\"pelanggan.csv\""))
}
