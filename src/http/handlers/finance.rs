use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::models::{CashClosing, Expense, PaymentMethod, User};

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
        .filter(CashClosing::branch_id.eq(user.branch_id))
        .order_by(CashClosing::closing_date.desc())
        .limit(30)
        .get()
        .await?;

    Ok(inertia::render(
        "Finance/Index",
        props! { expenses, closings },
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

    create!(CashClosing {
        id: laravel::str::uuid(),
        branch_id: user.branch_id.clone(),
        closing_date: input.closing_date,
        expected_amount: 0,
        counted_amount: input.counted_amount,
        note: input.note,
        closed_by: Some(user.id.clone()),
    })
    .await?;

    inertia::flash("toast", "Tutup kasir tercatat.")?;

    Ok(redirect!(index))
}
