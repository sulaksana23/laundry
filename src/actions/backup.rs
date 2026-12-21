use laravel::db;
use laravel::db::sqlx::AssertSqlSafe;
use serde_json::{json, Value};

/// Definisi tabel yang masuk backup (daftar putih kolom).
/// Lisensi Pro sengaja tidak disertakan: aktivasi tidak boleh berpindah lewat backup.
struct TableDef {
    key: &'static str,
    table: &'static str,
    columns: &'static [&'static str],
}

const TABLE_DEFS: &[TableDef] = &[
    TableDef {
        key: "customers",
        table: "laundry_customers",
        columns: &["id", "branch_id", "name", "phone", "created_at", "updated_at"],
    },
    TableDef {
        key: "services",
        table: "laundry_services",
        columns: &[
            "id",
            "branch_id",
            "name",
            "unit",
            "price_per_unit",
            "is_active",
            "description",
            "duration_minutes",
            "created_at",
            "updated_at",
        ],
    },
    TableDef {
        key: "orders",
        table: "laundry_orders",
        columns: &[
            "id",
            "branch_id",
            "customer_id",
            "service_id",
            "service_name_snapshot",
            "weight_kg",
            "quantity",
            "unit",
            "unit_price_snapshot",
            "amount",
            "paid_amount",
            "status",
            "due_at",
            "received_at",
            "updated_at",
            "express_fee",
            "delivery_fee",
            "discount_amount",
            "internal_note",
        ],
    },
    TableDef {
        key: "orderStatusHistory",
        table: "laundry_order_status_history",
        columns: &[
            "id",
            "branch_id",
            "order_id",
            "previous_status",
            "next_status",
            "actor_id",
            "changed_at",
        ],
    },
    TableDef {
        key: "payments",
        table: "laundry_payments",
        columns: &["id", "branch_id", "order_id", "amount", "method", "actor_id", "received_at"],
    },
    TableDef {
        key: "refunds",
        table: "laundry_order_refunds",
        columns: &["id", "branch_id", "order_id", "amount", "reason", "method", "actor_id", "created_at"],
    },
    TableDef {
        key: "expenses",
        table: "laundry_expenses",
        columns: &["id", "branch_id", "description", "category", "amount", "method", "incurred_at", "created_at"],
    },
    TableDef {
        key: "inventoryItems",
        table: "laundry_inventory_items",
        columns: &[
            "id",
            "branch_id",
            "name",
            "category",
            "unit",
            "quantity",
            "min_quantity",
            "unit_price",
            "created_at",
            "updated_at",
        ],
    },
    TableDef {
        key: "serviceInventoryRecipes",
        table: "laundry_service_inventory_recipes",
        columns: &[
            "id",
            "branch_id",
            "service_id",
            "item_id",
            "consume_at_status",
            "quantity_per_service_unit",
            "actor_id",
            "created_at",
            "updated_at",
        ],
    },
    TableDef {
        key: "cashClosings",
        table: "laundry_cash_closings",
        columns: &[
            "id",
            "branch_id",
            "closing_date",
            "expected_amount",
            "counted_amount",
            "note",
            "closed_by",
            "created_at",
            "updated_at",
        ],
    },
];

const DELETE_ORDER: &[&str] = &[
    "orderStatusHistory",
    "refunds",
    "payments",
    "orders",
    "serviceInventoryRecipes",
    "cashClosings",
    "expenses",
    "inventoryItems",
    "services",
    "customers",
];

const INSERT_ORDER: &[&str] = &[
    "customers",
    "services",
    "orders",
    "orderStatusHistory",
    "payments",
    "refunds",
    "expenses",
    "inventoryItems",
    "serviceInventoryRecipes",
    "cashClosings",
];

/// Tipe SQL untuk cast parameter saat memulihkan baris backup.
fn cast_for(table: &str, column: &str) -> &'static str {
    match column {
        "id" => {
            if table == "laundry_services" || table == "laundry_orders" {
                "text"
            } else {
                "uuid"
            }
        }
        "customer_id" | "item_id" => "uuid",
        "created_at" | "updated_at" | "changed_at" | "received_at" => "timestamptz",
        "due_at" | "incurred_at" | "closing_date" => "date",
        "weight_kg" | "quantity" | "min_quantity" | "quantity_per_service_unit" => "numeric",
        "amount" | "paid_amount" | "express_fee" | "delivery_fee" | "discount_amount"
        | "price_per_unit" | "unit_price" | "unit_price_snapshot" | "expected_amount"
        | "counted_amount" => "bigint",
        "is_active" | "cost_basis_confirmed" => "boolean",
        "duration_minutes" => "integer",
        _ => "text",
    }
}

fn def_of(key: &str) -> &'static TableDef {
    TABLE_DEFS
        .iter()
        .find(|def| def.key == key)
        .expect("table def exists")
}

/// Bangun backup JSON untuk satu cabang.
pub async fn build_branch_backup(branch_id: &str) -> laravel::Result<Value> {
    let branch_rows = db::query!(
        "SELECT id, name, timezone, phone, email, address FROM laundry_branches WHERE id = {branch_id} LIMIT 1"
    )
    .select()
    .await?;

    let branch = branch_rows
        .first()
        .map(|row| {
            json!({
                "id": row.try_get::<String>("id").unwrap_or_default(),
                "name": row.try_get::<String>("name").unwrap_or_default(),
                "timezone": row.try_get::<String>("timezone").unwrap_or_default(),
                "phone": row.try_get::<Option<String>>("phone").unwrap_or(None),
                "email": row.try_get::<Option<String>>("email").unwrap_or(None),
                "address": row.try_get::<Option<String>>("address").unwrap_or(None),
            })
        })
        .unwrap_or_else(|| json!({}));

    let mut tables = serde_json::Map::new();

    for def in TABLE_DEFS {
        let columns = def
            .columns
            .iter()
            .map(|column| format!("{column}::text AS {column}"))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT {columns} FROM {} WHERE branch_id = $1 ORDER BY 1",
            def.table
        );
        let rows = db::default_connection()?.query(AssertSqlSafe(sql.clone())).bind(branch_id).select().await?;

        let mut items = Vec::new();
        for row in rows {
            let mut object = serde_json::Map::new();
            for column in def.columns {
                let value: Option<String> = row.try_get::<Option<String>>(*column).unwrap_or(None);
                object.insert(
                    (*column).to_owned(),
                    value.map(Value::String).unwrap_or(Value::Null),
                );
            }
            items.push(Value::Object(object));
        }

        tables.insert(def.key.to_owned(), Value::Array(items));
    }

    Ok(json!({
        "kind": "laundryos-branch-backup",
        "version": 1,
        "branch": branch,
        "tables": tables,
    }))
}

/// Pulihkan backup ke cabang yang sama: data operasional diganti isi backup.
pub async fn restore_branch_backup(branch_id: &str, backup: &Value) -> laravel::Result<usize> {
    let tables = backup
        .get("tables")
        .and_then(|value| value.as_object())
        .cloned()
        .unwrap_or_default();

    let branch_id_owned = branch_id.to_owned();
    let tables_for_tx = tables.clone();

    let restored = db::transaction(async move |tx| {
        let mut restored = 0usize;

        for key in DELETE_ORDER {
            let def = def_of(key);
            let sql = format!("DELETE FROM {} WHERE branch_id = $1", def.table);
            tx.query(AssertSqlSafe(sql)).bind(&branch_id_owned).delete().await?;
        }

        for key in INSERT_ORDER {
            let def = def_of(key);
            let Some(rows) = tables_for_tx.get(*key).and_then(|value| value.as_array()) else {
                continue;
            };

            for row in rows {
                let Some(object) = row.as_object() else {
                    continue;
                };

                let columns: Vec<&str> = def.columns.to_vec();
                let placeholders: Vec<String> = columns
                    .iter()
                    .enumerate()
                    .map(|(i, column)| format!("${}::{}", i + 1, cast_for(def.table, column)))
                    .collect();
                let sql = format!(
                    "INSERT INTO {} ({}) VALUES ({})",
                    def.table,
                    columns.join(", "),
                    placeholders.join(", ")
                );

                let mut query = tx.query(AssertSqlSafe(sql));
                for column in &columns {
                    let value = object.get(*column).cloned().unwrap_or(Value::Null);
                    query = match value {
                        Value::Null => query.bind(None::<String>),
                        Value::String(text) => query.bind(text),
                        Value::Number(number) => query.bind(number.to_string()),
                        Value::Bool(flag) => query.bind(flag.to_string()),
                        other => query.bind(other.to_string()),
                    };
                }

                query.insert().await?;
                restored += 1;
            }
        }

        Ok(restored)
    })
    .await?;

    if let Some(branch) = backup.get("branch").and_then(|value| value.as_object()) {
        let name = branch.get("name").and_then(|v| v.as_str()).unwrap_or("Cabang");
        let timezone = branch
            .get("timezone")
            .and_then(|v| v.as_str())
            .unwrap_or("Asia/Makassar");
        let phone = branch.get("phone").and_then(|v| v.as_str()).map(|s| s.to_owned());
        let email = branch.get("email").and_then(|v| v.as_str()).map(|s| s.to_owned());
        let address = branch.get("address").and_then(|v| v.as_str()).map(|s| s.to_owned());

        db::default_connection()?
            .query("UPDATE laundry_branches SET name = $2, timezone = $3, phone = $4, email = $5, address = $6 WHERE id = $1")
            .bind(branch_id)
        .bind(name)
        .bind(timezone)
        .bind(phone)
        .bind(email)
        .bind(address)
        .update()
        .await?;
    }

    Ok(restored)
}
