use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::models::{
    Customer, Order, OrderRefund, OrderStatus, OrderStatusHistory, OrderUnit, Payment, PaymentMethod,
    Service, User, can_transition,
};

#[laravel::query]
#[derive(serde::Serialize)]
pub struct OrderFilters {
    pub search: Option<String>,
    pub status: Option<OrderStatus>,
    /// Filter jatuh tempo: `today` atau `overdue`, dihitung dari tanggal lokal cabang.
    pub due: Option<String>,
    /// Filter pembayaran: `unpaid` atau `paid`.
    pub payment: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreOrder {
    #[validate(required, label = "pelanggan")]
    pub customer_id: laravel::str::Uuid,
    #[validate(required, label = "layanan")]
    pub service_id: String,
    #[validate(required, label = "jumlah")]
    pub quantity: Decimal,
    #[validate(required, label = "tanggal selesai")]
    pub due_at: Date,
    #[serde(default)]
    pub express_fee: i64,
    #[serde(default)]
    pub delivery_fee: i64,
    #[serde(default)]
    pub discount_amount: i64,
    #[validate(max_length(500), label = "catatan internal")]
    pub internal_note: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RecordPayment {
    #[validate(required, label = "nominal")]
    pub amount: i64,
    pub method: PaymentMethod,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RefundOrder {
    #[validate(required, label = "nominal")]
    pub amount: i64,
    #[validate(required, min_length(3), max_length(300), label = "alasan")]
    pub reason: String,
    pub method: PaymentMethod,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CancelOrder {
    #[validate(required, min_length(3), max_length(300), label = "alasan")]
    pub reason: String,
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let customers = Customer::query()
        .filter(Customer::branch_id.eq(user.branch_id.clone()))
        .order_by(Customer::name.asc())
        .get()
        .await?;

    let services = Service::query()
        .filter(Service::branch_id.eq(user.branch_id))
        .filter(Service::is_active.eq(true))
        .order_by(Service::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Orders/New",
        props! { customers, services },
    ))
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<OrderFilters>,
) -> laravel::Result<Page> {
    let today = crate::actions::time::today_local();

    let mut query = Order::query()
        .filter(Order::branch_id.eq(user.branch_id.clone()))
        .filter(filters.search.as_deref().map(|term| Order::id.contains(term)))
        .filter(filters.status.map(|status| Order::status.eq(status)));

    match filters.due.as_deref() {
        Some("today") => {
            query = query
                .filter(Order::status.ne(OrderStatus::Completed))
                .filter(Order::status.ne(OrderStatus::Cancelled))
                .filter(Order::due_at.eq(today));
        }
        Some("overdue") => {
            query = query
                .filter(Order::status.ne(OrderStatus::Completed))
                .filter(Order::status.ne(OrderStatus::Cancelled))
                .filter(Order::due_at.lt(today));
        }
        _ => {}
    }

    // Filter pembayaran memakai ekspresi kolom: paid_amount < amount atau >= amount.
    let orders = match filters.payment.as_deref() {
        Some("unpaid") => query
            .filter(Order::status.ne(OrderStatus::Cancelled))
            .filter(Order::paid_amount.lt(Order::amount))
            .order_by(Order::received_at.desc())
            .paginate(20)
            .await?
            .appends(&filters),
        Some("paid") => query
            .filter(Order::status.ne(OrderStatus::Cancelled))
            .filter(Order::paid_amount.ge(Order::amount))
            .order_by(Order::received_at.desc())
            .paginate(20)
            .await?
            .appends(&filters),
        _ => query
            .order_by(Order::received_at.desc())
            .paginate(20)
            .await?
            .appends(&filters),
    };

    Ok(inertia::render("Orders/Index", props! { orders, filters }))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    order: Order,
) -> laravel::Result<Page> {
    if order.branch_id != user.branch_id {
        laravel::abort!(404);
    }

    let history = OrderStatusHistory::query()
        .filter(OrderStatusHistory::order_id.eq(order.id.clone()))
        .order_by(OrderStatusHistory::changed_at.desc())
        .get()
        .await?;

    let payments = Payment::query()
        .filter(Payment::order_id.eq(order.id.clone()))
        .order_by(Payment::received_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Orders/Show",
        props! { order, history, payments },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreOrder>,
) -> laravel::Result<Redirect> {
    let service = Service::query()
        .filter(Service::id.eq(input.service_id.clone()))
        .filter(Service::branch_id.eq(user.branch_id.clone()))
        .first()
        .await?;

    let Some(service) = service else {
        invalid!(service_id => "Layanan tidak ditemukan di cabang ini.");
    };

    let quantity = input.quantity.clone();

    if !Order::discount_allowed(
        quantity.clone(),
        service.price_per_unit,
        input.express_fee,
        input.delivery_fee,
        input.discount_amount,
    ) {
        invalid!(discount_amount => "Diskon melebihi subtotal dan biaya tambahan.");
    }

    let amount = Order::total(
        quantity.clone(),
        service.price_per_unit,
        input.express_fee,
        input.delivery_fee,
        input.discount_amount,
    );

    let unit = match service.unit {
        crate::models::ServiceUnit::Kg => OrderUnit::Kg,
        crate::models::ServiceUnit::Pcs => OrderUnit::Pcs,
        crate::models::ServiceUnit::Pasang => OrderUnit::Pasang,
    };

    let weight_kg = if unit == OrderUnit::Kg {
        quantity.clone()
    } else {
        Decimal::from(0)
    };

    let order_id = format!("ORD-{}", laravel::str::uuid().simple());

    let order = create!(Order {
        id: order_id,
        branch_id: user.branch_id.clone(),
        customer_id: input.customer_id,
        service_id: service.id.clone(),
        service_name_snapshot: service.name.clone(),
        weight_kg,
        quantity,
        unit,
        unit_price_snapshot: service.price_per_unit,
        amount,
        paid_amount: 0,
        express_fee: input.express_fee,
        delivery_fee: input.delivery_fee,
        discount_amount: input.discount_amount,
        internal_note: input.internal_note.unwrap_or_default(),
        status: OrderStatus::Received,
        due_at: input.due_at,
    })
    .await?;

    create!(OrderStatusHistory {
        id: laravel::str::uuid(),
        branch_id: user.branch_id.clone(),
        order_id: order.id.clone(),
        previous_status: None::<OrderStatus>,
        next_status: OrderStatus::Received,
        actor_id: user.id.clone(),
    })
    .await?;

    inertia::flash("toast", "Pesanan berhasil dibuat.")?;

    Ok(redirect!(show, order))
}

pub async fn advance(
    Authenticated(user): Authenticated<User>,
    mut order: Order,
) -> laravel::Result<Redirect> {
    if order.branch_id != user.branch_id {
        laravel::abort!(404);
    }

    let Some(next) = order.status.next() else {
        inertia::flash("error", "Status pesanan ini tidak bisa dilanjutkan.")?;
        return Ok(redirect!(show, order));
    };

    if !can_transition(order.status, next) {
        inertia::flash("error", "Transisi status tidak diizinkan.")?;
        return Ok(redirect!(show, order));
    }

    if !crate::actions::inventory::can_consume(
        &user.branch_id,
        &order.service_id,
        next,
        &order.quantity,
    )
    .await?
    {
        inertia::flash("error", "Stok bahan tidak cukup untuk tahap ini. Status tidak diubah.")?;
        return Ok(redirect!(show, order));
    }

    let previous = order.status;
    update!(order { status: next }).await?;

    crate::actions::inventory::consume_for_status(&user.branch_id, &user.id, &order, next).await?;

    create!(OrderStatusHistory {
        id: laravel::str::uuid(),
        branch_id: user.branch_id.clone(),
        order_id: order.id.clone(),
        previous_status: Some(previous),
        next_status: next,
        actor_id: user.id.clone(),
    })
    .await?;

    crate::actions::audit::record(
        &user.branch_id,
        &user.id,
        "order.status_changed",
        "order",
        &order.id,
        serde_json::json!({ "from": previous, "to": next }),
    )
    .await?;

    inertia::flash("toast", format!("Status pesanan menjadi {}.", next.label()))?;

    Ok(redirect!(show, order))
}

pub async fn record_payment(
    Authenticated(user): Authenticated<User>,
    mut order: Order,
    Valid(input): Valid<RecordPayment>,
) -> laravel::Result<Redirect> {
    if order.branch_id != user.branch_id {
        laravel::abort!(404);
    }

    if input.amount <= 0 {
        invalid!(amount => "Nominal pembayaran harus lebih dari 0.");
    }

    if order.status == OrderStatus::Cancelled {
        invalid!(amount => "Pesanan yang dibatalkan tidak dapat menerima pembayaran.");
    }

    let remaining = order.amount - order.paid_amount;
    if input.amount > remaining {
        invalid!(amount => "Pembayaran melebihi sisa tagihan.");
    }

    create!(Payment {
        id: laravel::str::uuid(),
        branch_id: user.branch_id.clone(),
        order_id: order.id.clone(),
        amount: input.amount,
        method: input.method,
        actor_id: user.id.clone(),
    })
    .await?;

    let paid_amount = order.paid_amount + input.amount;
    update!(order { paid_amount }).await?;

    inertia::flash("toast", "Pembayaran tercatat.")?;

    Ok(redirect!(show, order))
}

pub async fn cancel(
    Authenticated(user): Authenticated<User>,
    mut order: Order,
    Valid(input): Valid<CancelOrder>,
) -> laravel::Result<Redirect> {
    if order.branch_id != user.branch_id {
        laravel::abort!(404);
    }

    if !user.is_owner() {
        laravel::abort!(403, "Hanya pemilik yang dapat membatalkan pesanan.");
    }

    if order.status.is_terminal() {
        inertia::flash("error", "Pesanan yang sudah selesai atau dibatalkan tidak bisa dibatalkan.")?;
        return Ok(redirect!(show, order));
    }

    let previous = order.status;
    update!(order { status: OrderStatus::Cancelled }).await?;

    create!(OrderStatusHistory {
        id: laravel::str::uuid(),
        branch_id: user.branch_id.clone(),
        order_id: order.id.clone(),
        previous_status: Some(previous),
        next_status: OrderStatus::Cancelled,
        actor_id: user.id.clone(),
    })
    .await?;

    let _ = input.reason;

    inertia::flash("toast", "Pesanan dibatalkan.")?;

    Ok(redirect!(show, order))
}

pub async fn refund(
    Authenticated(user): Authenticated<User>,
    order: Order,
    Valid(input): Valid<RefundOrder>,
) -> laravel::Result<Redirect> {
    if order.branch_id != user.branch_id {
        laravel::abort!(404);
    }

    if order.status != OrderStatus::Cancelled {
        invalid!(amount => "Refund hanya untuk pesanan yang sudah dibatalkan.");
    }

    if input.amount <= 0 || input.amount > order.paid_amount {
        invalid!(amount => "Refund melebihi saldo pembayaran bersih.");
    }

    create!(OrderRefund {
        id: laravel::str::uuid(),
        branch_id: user.branch_id.clone(),
        order_id: order.id.clone(),
        amount: input.amount,
        reason: input.reason,
        method: input.method,
        actor_id: user.id.clone(),
    })
    .await?;

    inertia::flash("toast", "Refund tercatat.")?;

    Ok(redirect!(show, order))
}

/// Pencarian global: maksimal lima pesanan dan lima pelanggan per cabang.
pub async fn search(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<OrderFilters>,
) -> laravel::Result<Json<serde_json::Value>> {
    let term = filters.search.unwrap_or_default();
    if term.trim().chars().count() < 2 {
        return Ok(Json(serde_json::json!({ "orders": [], "customers": [] })));
    }

    let orders = Order::query()
        .filter(Order::branch_id.eq(user.branch_id.clone()))
        .filter(db::any([Order::id.contains(term.trim())]))
        .limit(5)
        .get()
        .await?;

    let customers = Customer::query()
        .filter(Customer::branch_id.eq(user.branch_id))
        .filter(db::any([
            Customer::name.contains(term.trim()),
            Customer::phone.contains(term.trim()),
        ]))
        .limit(5)
        .get()
        .await?;

    Ok(Json(serde_json::json!({ "orders": orders, "customers": customers })))
}
