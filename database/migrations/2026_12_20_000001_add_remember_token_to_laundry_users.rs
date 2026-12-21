use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("laundry_users", |table| {
            table.string("remember_token").nullable();
        })
        .await
}
