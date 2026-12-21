use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use sha2::{Digest, Sha256};

use crate::actions::csv::csv_cell;
use crate::actions::order_import::{analyze_order_csv, ImportService};
use crate::models::{
    Customer, Order, OrderStatus, OrderStatusHistory, OrderUnit, Service, ServiceUnit, User,
};

#[laravel::input]
#[validate(authenticated)]
pub struct ImportOrders {
    #[validate(required, label = "isi CSV")]
    pub csv: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let services = Service::query()
        .filter(Service::branch_id.eq(user.branch_id))
        .filter(Service::is_active.eq(true))
        .order_by(Service::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Orders/Import",
        props! { services },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ImportOrders>,
) -> laravel::Result<Redirect> {
    let services = Service::query()
        .filter(Service::branch_id.eq(user.branch_id.clone()))
        .filter(Service::is_active.eq(true))
        .get()
        .await?;

    let import_services: Vec<ImportService> = services
        .iter()
        .map(|service| ImportService {
            id: service.id.clone(),
            name: service.name.clone(),
            unit: service.unit,
            price: service.price_per_unit,
        })
        .collect();

    let analysis = analyze_order_csv(&input.csv, &import_services);

    if let Some(fatal) = analysis.fatal_error {
        invalid!(csv => fatal);
    }

    let mut inserted = 0usize;
    let mut errors: Vec<String> = analysis
        .errors
        .iter()
        .map(|error| format!("Baris {}: {}", error.row, error.message))
        .collect();

    let file_hash = format!("{:x}", Sha256::digest(input.csv.as_bytes()));

    // Cegah berkas yang sama diimpor dua kali pada cabang ini.
    let already = crate::models::AuditEvent::query()
        .filter(crate::models::AuditEvent::branch_id.eq(user.branch_id.clone()))
        .filter(crate::models::AuditEvent::action.eq("orders.imported"))
        .filter(crate::models::AuditEvent::entity_type.eq("order_batch"))
        .filter(crate::models::AuditEvent::entity_id.eq(file_hash.clone()))
        .exists()
        .await?;

    if already {
        inertia::flash("error", "Berkas ini sudah pernah diimpor pada cabang ini.")?;
        return Ok(redirect!(index));
    }

    for candidate in &analysis.valid {
        let due_at = match candidate.due_at.parse::<Date>() {
            Ok(date) => date,
            Err(_) => {
                errors.push(format!("Baris {}: tanggal tidak valid.", candidate.row));
                continue;
            }
        };

        // Pelanggan: pakai yang sudah ada dengan nomor sama, atau buat baru.
        let existing = Customer::query()
            .filter(Customer::branch_id.eq(user.branch_id.clone()))
            .filter(Customer::phone.eq(candidate.customer_phone.clone()))
            .first()
            .await?;

        let customer_id = match existing {
            Some(customer) => customer.id,
            None => {
                let created = create!(Customer {
                    id: laravel::str::uuid(),
                    branch_id: user.branch_id.clone(),
                    name: candidate.customer_name.clone(),
                    phone: candidate.customer_phone.clone(),
                })
                .await?;
                created.id
            }
        };

        let order_id = format!("LND-{}-{}", "IMP", laravel::str::uuid().simple());

        create!(Order {
            id: order_id.clone(),
            branch_id: user.branch_id.clone(),
            customer_id,
            service_id: candidate.service_id.clone(),
            service_name_snapshot: candidate.service_name.clone(),
            weight_kg: if candidate.unit == OrderUnit::Kg {
                candidate.quantity.clone()
            } else {
                Decimal::from(0)
            },
            quantity: candidate.quantity.clone(),
            unit: candidate.unit,
            unit_price_snapshot: candidate.unit_price,
            amount: candidate.amount,
            paid_amount: 0,
            express_fee: candidate.express_fee,
            delivery_fee: candidate.delivery_fee,
            discount_amount: candidate.discount_amount,
            internal_note: candidate.internal_note.clone(),
            status: OrderStatus::Received,
            due_at,
        })
        .await?;

        create!(OrderStatusHistory {
            id: laravel::str::uuid(),
            branch_id: user.branch_id.clone(),
            order_id,
            previous_status: None::<OrderStatus>,
            next_status: OrderStatus::Received,
            actor_id: user.id.clone(),
        })
        .await?;

        inserted += 1;
    }

    crate::actions::audit::record(
        &user.branch_id,
        &user.id,
        "orders.imported",
        "order_batch",
        &file_hash,
        serde_json::json!({ "valid_rows": inserted, "errors": errors.len() }),
    )
    .await?;

    inertia::flash(
        "toast",
        format!("Impor selesai: {} pesanan tersimpan, {} baris bermasalah.", inserted, errors.len()),
    )?;

    Ok(redirect!(index))
}

/// Ekspor seluruh pesanan cabang sebagai CSV.
pub async fn export(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let orders = Order::query()
        .filter(Order::branch_id.eq(user.branch_id))
        .order_by(Order::received_at.desc())
        .get()
        .await?;

    let mut out = String::from(
        "id,layanan,jumlah,satuan,harga_satuan,total,dibayar,status,jatuh_tempo,catatan_internal\n",
    );

    for order in orders {
        let row = [
            csv_cell(&order.id, false),
            csv_cell(&order.service_name_snapshot, false),
            csv_cell(&order.quantity.to_string(), true),
            csv_cell(order.unit.label(), false),
            csv_cell(&order.unit_price_snapshot.to_string(), true),
            csv_cell(&order.amount.to_string(), true),
            csv_cell(&order.paid_amount.to_string(), true),
            csv_cell(order.status.label(), false),
            csv_cell(&order.due_at.to_string(), false),
            csv_cell(&order.internal_note, false),
        ];
        out.push_str(&row.join(","));
        out.push('\n');
    }

    Ok(Response::new(out)
        .with_header("Content-Type", "text/csv; charset=utf-8")
        .with_header("Content-Disposition", "attachment; filename=\"pesanan.csv\""))
}

fn _unused(_: ServiceUnit) {}
