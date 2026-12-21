use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;

use crate::actions::csv::csv_cell;
use crate::models::{Branch, Expense, Order, OrderStatus, Payment, PaymentMethod, User, UserBranchAccess};

#[laravel::query]
#[derive(serde::Serialize)]
pub struct ReportFilters {
    pub from: Option<String>,
    pub to: Option<String>,
}

fn parse_date(value: &str) -> Option<Date> {
    value.parse::<Date>().ok()
}

fn days_between(from: Date, to: Date) -> i64 {
    let mut count = 0i64;
    let mut cursor = from;
    while cursor < to && count < 1000 {
        cursor = cursor + 1.days();
        count += 1;
    }
    if cursor < to {
        return 1000;
    }
    count
}

fn local_date(timestamp: laravel::time::Timestamp) -> Date {
    timestamp
        .in_tz("Asia/Makassar")
        .map(|zoned| zoned.date())
        .unwrap_or_else(|_| laravel::now().date())
}

fn today_local() -> Date {
    laravel::now()
        .in_tz("Asia/Makassar")
        .map(|zoned| zoned.date())
        .unwrap_or_else(|_| laravel::now().date())
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    let branch_id = user.branch_id.clone();

    let today = today_local();
    let to = filters.to.as_deref().and_then(parse_date).unwrap_or(today);
    let from = filters
        .from
        .as_deref()
        .and_then(parse_date)
        .unwrap_or_else(|| to - 30.days());

    let span = days_between(from, to);
    if span < 0 {
        laravel::validation::invalid!(from => "Tanggal mulai harus sebelum tanggal akhir.");
    }
    if span > 366 {
        laravel::validation::invalid!(to => "Rentang laporan maksimal 366 hari.");
    }

    let orders = Order::query()
        .filter(Order::branch_id.eq(branch_id.clone()))
        .get()
        .await?;

    let in_range = |date: Date| date >= from && date <= to;

    let order_count = orders
        .iter()
        .filter(|order| in_range(local_date(order.received_at)))
        .count();

    let gross: i64 = orders
        .iter()
        .filter(|order| order.status != OrderStatus::Cancelled)
        .filter(|order| in_range(local_date(order.received_at)))
        .map(|order| order.amount)
        .sum();

    let payments = Payment::query()
        .filter(Payment::branch_id.eq(branch_id.clone()))
        .get()
        .await?;

    let received: i64 = payments
        .iter()
        .filter(|payment| in_range(local_date(payment.received_at)))
        .map(|payment| payment.amount)
        .sum();

    let expenses = Expense::query()
        .filter(Expense::branch_id.eq(branch_id))
        .get()
        .await?;

    let expense_total: i64 = expenses
        .iter()
        .filter(|expense| in_range(expense.incurred_at))
        .map(|expense| expense.amount)
        .sum();

    // Perbandingan dengan periode sebelumnya yang sama panjang.
    let previous_to = from - 1.days();
    let previous_from = previous_to - span.max(0).days();

    let previous_received: i64 = payments
        .iter()
        .filter(|payment| {
            let date = local_date(payment.received_at);
            date >= previous_from && date <= previous_to
        })
        .map(|payment| payment.amount)
        .sum();

    // Ringkasan per metode pembayaran.
    let mut by_method: Vec<serde_json::Value> = Vec::new();
    for method in [
        PaymentMethod::Cash,
        PaymentMethod::Transfer,
        PaymentMethod::Qris,
        PaymentMethod::Other,
    ] {
        let total: i64 = payments
            .iter()
            .filter(|payment| payment.method == method)
            .filter(|payment| in_range(local_date(payment.received_at)))
            .map(|payment| payment.amount)
            .sum();

        by_method.push(serde_json::json!({ "method": method.label(), "total": total }));
    }

    // Rekap lintas cabang untuk pemilik.
    let access = UserBranchAccess::query()
        .filter(UserBranchAccess::user_id.eq(user.id.clone()))
        .get()
        .await?;

    let mut branch_rows: Vec<serde_json::Value> = Vec::new();
    for entry in access {
        if let Some(branch) = Branch::query()
            .filter(Branch::id.eq(entry.branch_id.clone()))
            .first()
            .await?
        {
            let branch_payments = Payment::query()
                .filter(Payment::branch_id.eq(branch.id.clone()))
                .get()
                .await?;

            let income: i64 = branch_payments
                .iter()
                .filter(|payment| in_range(local_date(payment.received_at)))
                .map(|payment| payment.amount)
                .sum();

            branch_rows.push(serde_json::json!({
                "id": branch.id,
                "name": branch.name,
                "income": income,
            }));
        }
    }

    Ok(inertia::render(
        "Reports/Index",
        props! {
            order_count,
            gross,
            received,
            expense_total,
            net => received - expense_total,
            previous_received,
            by_method,
            branch_rows,
            from => from.to_string(),
            to => to.to_string(),
        },
    ))
}


/// Ekspor ringkasan laporan untuk rentang tanggal sebagai CSV.
pub async fn export(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Response> {
    let branch_id = user.branch_id.clone();

    let today = today_local();
    let to = filters.to.as_deref().and_then(parse_date).unwrap_or(today);
    let from = filters
        .from
        .as_deref()
        .and_then(parse_date)
        .unwrap_or_else(|| to - 30.days());

    let span = days_between(from, to);
    if span < 0 || span > 366 {
        laravel::validation::invalid!(to => "Rentang laporan harus 0–366 hari.");
    }

    let in_range = |date: Date| date >= from && date <= to;

    let orders = Order::query()
        .filter(Order::branch_id.eq(branch_id.clone()))
        .get()
        .await?;

    let payments = Payment::query()
        .filter(Payment::branch_id.eq(branch_id.clone()))
        .get()
        .await?;

    let expenses = Expense::query()
        .filter(Expense::branch_id.eq(branch_id))
        .get()
        .await?;

    let order_count = orders
        .iter()
        .filter(|order| in_range(local_date(order.received_at)))
        .count();
    let gross: i64 = orders
        .iter()
        .filter(|order| order.status != OrderStatus::Cancelled && in_range(local_date(order.received_at)))
        .map(|order| order.amount)
        .sum();
    let received: i64 = payments
        .iter()
        .filter(|payment| in_range(local_date(payment.received_at)))
        .map(|payment| payment.amount)
        .sum();
    let expense_total: i64 = expenses
        .iter()
        .filter(|expense| in_range(expense.incurred_at))
        .map(|expense| expense.amount)
        .sum();

    let mut out = String::from("metrik,nilai\n");
    out.push_str(&format!("periode,{} s/d {}\n", from, to));
    out.push_str(&format!("jumlah_pesanan,{}\n", order_count));
    out.push_str(&format!("total_tagihan,{}\n", gross));
    out.push_str(&format!("penerimaan,{}\n", received));
    out.push_str(&format!("pengeluaran,{}\n", expense_total));
    out.push_str(&format!("bersih,{}\n", received - expense_total));

    out.push_str("\nmetode,total\n");
    for method in [
        PaymentMethod::Cash,
        PaymentMethod::Transfer,
        PaymentMethod::Qris,
        PaymentMethod::Other,
    ] {
        let total: i64 = payments
            .iter()
            .filter(|payment| payment.method == method && in_range(local_date(payment.received_at)))
            .map(|payment| payment.amount)
            .sum();
        out.push_str(&format!("{},{}\n", csv_cell(method.label(), false), total));
    }

    Ok(Response::new(out)
        .with_header("Content-Type", "text/csv; charset=utf-8")
        .with_header("Content-Disposition", "attachment; filename=\"laporan.csv\""))
}
