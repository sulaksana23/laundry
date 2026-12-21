use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Database yang sudah berisi skema versi Next.js belum punya kolom ini.
    // Cek dulu supaya migrasi aman dijalankan ulang.
    if !tx.schema().has_column("laundry_users", "remember_token").await? {
        tx.schema()
            .alter("laundry_users", |table| {
                table.string("remember_token").nullable();
            })
            .await?;
    }

    Ok(())
}
