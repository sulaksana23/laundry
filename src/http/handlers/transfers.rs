use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{
    Branch, Customer, Order, OrderRefund, OrderStatus, OrderStatusHistory, OrderTransfer, Payment, Service,
    User,
};

#[laravel::input]
#[validate(authenticated)]
pub struct TransferOrder {
    #[validate(required, label = "cabang tujuan")]
    pub to_branch_id: String,
    #[serde(default)]
    pub note: String,
}

/// Status yang masih boleh dipindahkan antar cabang.
fn transferable(status: OrderStatus) -> bool {
    matches!(
        status,
        OrderStatus::Received
            | OrderStatus::Washing
            | OrderStatus::Drying
            | OrderStatus::Ironing
            | OrderStatus::Ready
    )
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let branches = Branch::query()
        .order_by(Branch::name.asc())
        .get()
        .await?;

    let transfers = OrderTransfer::query()
        .order_by(OrderTransfer::created_at.desc())
        .limit(50)
        .get()
        .await?;

    Ok(inertia::render(
        "Transfers/Index",
        props! { branches, transfers, current_branch => user.branch_id },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut order: Order,
    Valid(input): Valid<TransferOrder>,
) -> laravel::Result<Redirect> {
    if order.branch_id != user.branch_id {
        laravel::abort!(404);
    }

    if input.to_branch_id == user.branch_id {
        inertia::flash("error", "Pesanan sudah berada di cabang tujuan.")?;
        return Ok(redirect!(crate::http::handlers::orders::show, order));
    }

    if !transferable(order.status) {
        inertia::flash("error", "Pesanan yang sudah selesai atau dibatalkan tidak dapat dipindahkan.")?;
        return Ok(redirect!(crate::http::handlers::orders::show, order));
    }

    let destination = Branch::query()
        .filter(Branch::id.eq(input.to_branch_id.clone()))
        .first()
        .await?;

    let Some(destination) = destination else {
        inertia::flash("error", "Cabang tujuan tidak ditemukan.")?;
        return Ok(redirect!(crate::http::handlers::orders::show, order));
    };

    // Layanan dengan nama dan satuan sama harus ada di cabang tujuan.
    let unit_label = order.unit.label().to_owned();
    let destination_service = Service::query()
        .filter(Service::branch_id.eq(input.to_branch_id.clone()))
        .filter(Service::name.eq(order.service_name_snapshot.clone()))
        .filter(Service::is_active.eq(true))
        .get()
        .await?
        .into_iter()
        .find(|service| service.unit.label() == unit_label);

    let Some(destination_service) = destination_service else {
        inertia::flash(
            "error",
            format!(
                "Layanan \"{}\" ({}) belum ada di cabang tujuan. Tambahkan dulu di cabang tersebut.",
                order.service_name_snapshot,
                order.unit.label()
            ),
        )?;
        return Ok(redirect!(crate::http::handlers::orders::show, order));
    };

    // Pelanggan tujuan: pakai yang sudah ada dengan nomor sama, atau buat baru.
    let customer = Customer::query()
        .filter(Customer::id.eq(order.customer_id))
        .first()
        .await?;

    let Some(source_customer) = customer else {
        laravel::abort!(404);
    };

    let existing_customer = Customer::query()
        .filter(Customer::branch_id.eq(input.to_branch_id.clone()))
        .filter(Customer::phone.eq(source_customer.phone.clone()))
        .first()
        .await?;

    let destination_customer_id = match existing_customer {
        Some(customer) => customer.id,
        None => {
            let created = create!(Customer {
                id: laravel::str::uuid(),
                branch_id: input.to_branch_id.clone(),
                name: source_customer.name.clone(),
                phone: source_customer.phone.clone(),
            })
            .await?;
            created.id
        }
    };

    let from_branch_id = order.branch_id.clone();
    let order_id = order.id.clone();

    // Pindahkan pesanan, pembayaran, refund, dan riwayat ke cabang tujuan.
    let payments = Payment::query()
        .filter(Payment::order_id.eq(order_id.clone()))
        .filter(Payment::branch_id.eq(from_branch_id.clone()))
        .get()
        .await?;

    for mut payment in payments {
        laravel::model::update!(payment { branch_id: input.to_branch_id.clone() }).await?;
    }

    let refunds = OrderRefund::query()
        .filter(OrderRefund::order_id.eq(order_id.clone()))
        .filter(OrderRefund::branch_id.eq(from_branch_id.clone()))
        .get()
        .await?;

    for mut refund in refunds {
        laravel::model::update!(refund { branch_id: input.to_branch_id.clone() }).await?;
    }

    let history = OrderStatusHistory::query()
        .filter(OrderStatusHistory::order_id.eq(order_id.clone()))
        .filter(OrderStatusHistory::branch_id.eq(from_branch_id.clone()))
        .get()
        .await?;

    for mut entry in history {
        laravel::model::update!(entry { branch_id: input.to_branch_id.clone() }).await?;
    }

    laravel::model::update!(order {
        branch_id: input.to_branch_id.clone(),
        customer_id: destination_customer_id,
        service_id: destination_service.id.clone(),
    })
    .await?;

    create!(OrderTransfer {
        id: laravel::str::uuid(),
        order_id: order_id.clone(),
        from_branch_id: from_branch_id.clone(),
        to_branch_id: input.to_branch_id.clone(),
        actor_id: user.id.clone(),
        note: input.note.chars().take(200).collect::<String>(),
    })
    .await?;

    crate::actions::audit::record(
        &from_branch_id,
        &user.id,
        "order.transferred_out",
        "order",
        &order_id,
        serde_json::json!({ "to_branch": destination.name, "note": input.note }),
    )
    .await?;

    crate::actions::audit::record(
        &input.to_branch_id,
        &user.id,
        "order.transferred_in",
        "order",
        &order_id,
        serde_json::json!({ "from_branch": from_branch_id, "note": input.note }),
    )
    .await?;

    inertia::flash("toast", format!("Pesanan dipindahkan ke {}.", destination.name))?;

    Ok(redirect!(index))
}
