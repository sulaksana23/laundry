use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::time::local_date;
use crate::models::{CashClosing, Expense, Payment, PaymentMethod, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreExpense {
    #[validate(required, min_length(2), max_length(200), label = "deskripsi")]
    pub description: String,
    #[validate(required, max_length(60), label = "kategori")]
    pub category: String,
    #[validate(required, label = "nominal")]
    pub amount: i64,
    pub method: PaymentMethod,
    #[validate(required, label = "tanggal")]
    pub incurred_at: Date,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CloseCash {
    #[validate(required, label = "tanggal")]
    pub closing_date: Date,
    #[validate(required, label = "kas terhitung")]
    pub counted_amount: i64,
    pub note: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let expenses = Expense::query()
        .filter(Expense::branch_id.eq(user.branch_id.clone()))
        .order_by(Expense::incurred_at.desc())
        .limit(50)
        .get()
        .await?;

    let closings = CashClosing::query()
        .filter(CashClosing::branch_id.eq(user.branch_id.clone()))
        .order_by(CashClosing::closing_date.desc())
        .limit(30)
        .get()
        .await?;

    // Perkiraan kas hari ini: pembayaran tunai dikurangi pengeluaran tunai pada tanggal lokal cabang.
    let today = crate::actions::time::today_local();
    let payments = Payment::query()
        .filter(Payment::branch_id.eq(user.branch_id.clone()))
        .get()
        .await?;

    let cash_in: i64 = payments
        .iter()
        .filter(|payment| payment.method == PaymentMethod::Cash && local_date(payment.received_at) == today)
        .map(|payment| payment.amount)
        .sum();

    let cash_out: i64 = expenses
        .iter()
        .filter(|expense| expense.method == PaymentMethod::Cash && expense.incurred_at == today)
        .map(|expense| expense.amount)
        .sum();

    let expected_cash = cash_in - cash_out;

    Ok(inertia::render(
        "Finance/Index",
        props! { expenses, closings, expected_cash, cash_in, cash_out, today => today.to_string() },
    ))
}

pub async fn store_expense(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreExpense>,
) -> laravel::Result<Redirect> {
    if input.amount <= 0 {
        laravel::validation::invalid!(amount => "Nominal pengeluaran harus lebih dari 0.");
    }

    create!(Expense {
        id: laravel::str::uuid(),
        branch_id: user.branch_id.clone(),
        description: input.description,
        category: input.category,
        amount: input.amount,
        method: input.method,
        incurred_at: input.incurred_at,
    })
    .await?;

    inertia::flash("toast", "Pengeluaran tercatat.")?;

    Ok(redirect!(index))
}

pub async fn close_cash(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CloseCash>,
) -> laravel::Result<Redirect> {
    if input.counted_amount < 0 {
        laravel::validation::invalid!(counted_amount => "Kas terhitung tidak boleh negatif.");
    }

    // Hitung perkiraan kas untuk tanggal tutup: pembayaran tunai − pengeluaran tunai.
    let payments = Payment::query()
        .filter(Payment::branch_id.eq(user.branch_id.clone()))
        .get()
        .await?;

    let cash_in: i64 = payments
        .iter()
        .filter(|payment| payment.method == PaymentMethod::Cash && local_date(payment.received_at) == input.closing_date)
        .map(|payment| payment.amount)
        .sum();

    let expenses = Expense::query()
        .filter(Expense::branch_id.eq(user.branch_id.clone()))
        .get()
        .await?;

    let cash_out: i64 = expenses
        .iter()
        .filter(|expense| expense.method == PaymentMethod::Cash && expense.incurred_at == input.closing_date)
        .map(|expense| expense.amount)
        .sum();

    let expected_amount = cash_in - cash_out;

    let existing = CashClosing::query()
        .filter(CashClosing::branch_id.eq(user.branch_id.clone()))
        .filter(CashClosing::closing_date.eq(input.closing_date))
        .first()
        .await?;

    match existing {
        Some(mut closing) => {
            laravel::model::update!(closing {
                expected_amount,
                counted_amount: input.counted_amount,
                note: input.note.clone(),
                closed_by: Some(user.id.clone()),
            })
            .await?;
        }
        None => {
            create!(CashClosing {
                id: laravel::str::uuid(),
                branch_id: user.branch_id.clone(),
                closing_date: input.closing_date,
                expected_amount,
                counted_amount: input.counted_amount,
                note: input.note,
                closed_by: Some(user.id.clone()),
            })
            .await?;
        }
    }

    inertia::flash("toast", "Tutup kasir tercatat.")?;

    Ok(redirect!(index))
}
