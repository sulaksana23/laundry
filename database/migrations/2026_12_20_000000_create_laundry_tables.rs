use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("laundry_branches").await? {
        tx.schema()
            .create("laundry_branches", |table| {
            table.string("id").primary();
            table.string("name");
            table.string("timezone").default("Asia/Makassar");
            table.string("phone").nullable();
            table.string("email").nullable();
            table.text("address").nullable();
            table.timestamp("created_at").use_current();
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_users").await? {
        tx.schema()
            .create("laundry_users", |table| {
            table.string("id").primary();
            table.string("branch_id").references("laundry_branches").cascade_on_delete();
            table.string("full_name");
            table.string("email");
            table.text("password_hash");
            table.string("role").default("owner");
            table.boolean("is_active").default(true);
            table.integer("session_version").default(0);
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.index(["branch_id"]);
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_user_branch_access").await? {
        tx.schema()
            .create("laundry_user_branch_access", |table| {
            table.string("user_id").references("laundry_users").cascade_on_delete();
            table.string("branch_id").references("laundry_branches").cascade_on_delete();
            table.timestamp("created_at").use_current();
            table.primary(["user_id", "branch_id"]);
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_customers").await? {
        tx.schema()
            .create("laundry_customers", |table| {
            table.uuid("id").primary();
            table.string("branch_id").references("laundry_branches");
            table.string("name");
            table.string("phone");
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.unique(["branch_id", "phone"]);
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_services").await? {
        tx.schema()
            .create("laundry_services", |table| {
            table.string("id").primary();
            table.string("branch_id").references("laundry_branches");
            table.string("name");
            table.text("description").default("");
            table.string("unit");
            table.big_integer("price_per_unit");
            table.integer("duration_minutes").default(2880);
            table.boolean("is_active").default(true);
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.unique(["branch_id", "name"]);
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_orders").await? {
        tx.schema()
            .create("laundry_orders", |table| {
            table.string("id").primary();
            table.string("branch_id").references("laundry_branches");
            table.uuid("customer_id").references("laundry_customers");
            table.string("service_id").references("laundry_services");
            table.string("service_name_snapshot");
            table.decimal("weight_kg", 8, 2).default(0);
            table.decimal("quantity", 10, 3);
            table.string("unit").default("kg");
            table.big_integer("unit_price_snapshot");
            table.big_integer("amount");
            table.big_integer("paid_amount").default(0);
            table.big_integer("express_fee").default(0);
            table.big_integer("delivery_fee").default(0);
            table.big_integer("discount_amount").default(0);
            table.text("internal_note").default("");
            table.string("status").default("received");
            table.date("due_at");
            table.timestamp("received_at").use_current();
            table.timestamp("updated_at").use_current();
            table.index(["branch_id", "received_at"]);
            table.index(["branch_id", "status", "due_at"]);
            table.index(["branch_id", "customer_id"]);
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_order_status_history").await? {
        tx.schema()
            .create("laundry_order_status_history", |table| {
            table.uuid("id").primary();
            table.string("branch_id").references("laundry_branches");
            table.string("order_id").references("laundry_orders");
            table.string("previous_status").nullable();
            table.string("next_status");
            table.string("actor_id");
            table.timestamp("changed_at").use_current();
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_payments").await? {
        tx.schema()
            .create("laundry_payments", |table| {
            table.uuid("id").primary();
            table.string("branch_id").references("laundry_branches").cascade_on_delete();
            table.string("order_id").references("laundry_orders").cascade_on_delete();
            table.big_integer("amount");
            table.string("method");
            table.string("actor_id");
            table.timestamp("received_at").use_current();
            table.index(["branch_id", "received_at"]);
            table.index(["branch_id", "order_id"]);
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_order_refunds").await? {
        tx.schema()
            .create("laundry_order_refunds", |table| {
            table.uuid("id").primary();
            table.string("branch_id").references("laundry_branches").cascade_on_delete();
            table.string("order_id").references("laundry_orders").cascade_on_delete();
            table.big_integer("amount");
            table.text("reason");
            table.string("method");
            table.string("actor_id");
            table.timestamp("created_at").use_current();
            table.index(["branch_id", "created_at"]);
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_expenses").await? {
        tx.schema()
            .create("laundry_expenses", |table| {
            table.uuid("id").primary();
            table.string("branch_id").references("laundry_branches").cascade_on_delete();
            table.text("description");
            table.string("category");
            table.big_integer("amount");
            table.string("method");
            table.date("incurred_at");
            table.timestamp("created_at").use_current();
            table.index(["branch_id", "incurred_at"]);
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_inventory_items").await? {
        tx.schema()
            .create("laundry_inventory_items", |table| {
            table.uuid("id").primary();
            table.string("branch_id").references("laundry_branches").cascade_on_delete();
            table.string("name");
            table.string("category");
            table.string("unit");
            table.decimal("quantity", 12, 3).default(0);
            table.decimal("min_quantity", 12, 3).default(0);
            table.big_integer("unit_price").default(0);
            table.boolean("cost_basis_confirmed").default(false);
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.unique(["branch_id", "name"]);
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_inventory_movements").await? {
        tx.schema()
            .create("laundry_inventory_movements", |table| {
            table.uuid("id").primary();
            table.string("branch_id").references("laundry_branches").cascade_on_delete();
            table.uuid("item_id").references("laundry_inventory_items").cascade_on_delete();
            table.string("movement_type");
            table.decimal("quantity_delta", 12, 3);
            table.text("note");
            table.string("actor_id");
            table.big_integer("cost_amount").nullable();
            table.string("order_id").nullable();
            table.timestamp("created_at").use_current();
            table.index(["branch_id", "created_at"]);
            table.index(["branch_id", "item_id", "created_at"]);
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_service_inventory_recipes").await? {
        tx.schema()
            .create("laundry_service_inventory_recipes", |table| {
            table.uuid("id").primary();
            table.string("branch_id").references("laundry_branches").cascade_on_delete();
            table.string("service_id");
            table.uuid("item_id");
            table.string("consume_at_status");
            table.decimal("quantity_per_service_unit", 12, 3);
            table.string("actor_id");
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.unique(["branch_id", "service_id", "item_id", "consume_at_status"]);
            table.index(["branch_id", "service_id", "consume_at_status"]);
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_cash_closings").await? {
        tx.schema()
            .create("laundry_cash_closings", |table| {
            table.uuid("id").primary();
            table.string("branch_id").references("laundry_branches").cascade_on_delete();
            table.date("closing_date");
            table.big_integer("expected_amount");
            table.big_integer("counted_amount");
            table.text("note").nullable();
            table.string("closed_by").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.unique(["branch_id", "closing_date"]);
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_licenses").await? {
        tx.schema()
            .create("laundry_licenses", |table| {
            table.uuid("id").primary();
            table.string("branch_id").unique().references("laundry_branches").cascade_on_delete();
            table.text("license_key");
            table.string("holder_name");
            table.string("holder_email").nullable();
            table.string("plan").default("pro");
            table.date("expires_at").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_audit_events").await? {
        tx.schema()
            .create("laundry_audit_events", |table| {
            table.uuid("id").primary();
            table.string("branch_id").references("laundry_branches").cascade_on_delete();
            table.string("actor_id");
            table.string("action");
            table.string("entity_type");
            table.string("entity_id");
            table.jsonb("metadata").default("{}");
            table.timestamp("created_at").use_current();
            table.index(["branch_id", "created_at"]);
            table.index(["branch_id", "entity_type", "entity_id", "created_at"]);
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_rate_limits").await? {
        tx.schema()
            .create("laundry_rate_limits", |table| {
            table.string("key_hash").primary();
            table.small_integer("attempts");
            table.timestamp("window_started_at");
            table.timestamp("updated_at").use_current();
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_reconciliation_imports").await? {
        tx.schema()
            .create("laundry_reconciliation_imports", |table| {
            table.uuid("id").primary();
            table.string("branch_id").references("laundry_branches").cascade_on_delete();
            table.string("file_hash");
            table.string("file_name");
            table.string("actor_id");
            table.integer("row_count");
            table.timestamp("created_at").use_current();
            table.unique(["branch_id", "file_hash"]);
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_reconciliation_rows").await? {
        tx.schema()
            .create("laundry_reconciliation_rows", |table| {
            table.uuid("id").primary();
            table.string("branch_id").references("laundry_branches").cascade_on_delete();
            table.uuid("import_id").references("laundry_reconciliation_imports").cascade_on_delete();
            table.integer("line_number");
            table.timestamp("transaction_at");
            table.big_integer("amount");
            table.string("method");
            table.text("reference").default("");
            table.text("description").default("");
            table.string("status").default("pending");
            table.uuid("matched_payment_id").nullable().references("laundry_payments").null_on_delete();
            table.timestamp("created_at").use_current();
            table.unique(["import_id", "line_number"]);
            table.index(["branch_id", "status", "transaction_at"]);
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_order_transfers").await? {
        tx.schema()
            .create("laundry_order_transfers", |table| {
            table.uuid("id").primary();
            table.string("order_id");
            table.string("from_branch_id").references("laundry_branches").cascade_on_delete();
            table.string("to_branch_id").references("laundry_branches").cascade_on_delete();
            table.string("actor_id");
            table.text("note").default("");
            table.timestamp("created_at").use_current();
            table.index(["to_branch_id", "created_at"]);
            table.index(["order_id", "created_at"]);
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_order_notifications").await? {
        tx.schema()
            .create("laundry_order_notifications", |table| {
            table.uuid("id").primary();
            table.string("branch_id").references("laundry_branches").cascade_on_delete();
            table.string("order_id");
            table.string("channel").default("whatsapp");
            table.string("kind");
            table.string("status").default("queued");
            table.string("recipient_phone");
            table.text("message");
            table.string("actor_id").nullable();
            table.timestamp("sent_at").nullable();
            table.timestamp("created_at").use_current();
            table.index(["branch_id", "created_at"]);
            table.index(["order_id", "created_at"]);
            })
            .await?;
    }

    if !tx.schema().has_table("laundry_demo_seed_runs").await? {
        tx.schema()
            .create("laundry_demo_seed_runs", |table| {
            table.string("branch_id").primary().references("laundry_branches").cascade_on_delete();
            table.timestamp("seeded_at").use_current();
            })
            .await?;
    }

    Ok(())
}
