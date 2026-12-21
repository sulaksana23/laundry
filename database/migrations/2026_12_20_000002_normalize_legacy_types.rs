use laravel::db::AnyTransaction;

/// Database yang berasal dari versi Next.js memakai `uuid` untuk
/// `laundry_users.id` dan `laundry_user_branch_access.user_id`, sedangkan
/// aplikasi Rust menyimpan id sebagai teks. Migrasi ini menyeragamkan tipe
/// kolom tersebut ke `text` tanpa mengubah data.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    let legacy = tx
        .query(
            "select data_type from information_schema.columns \
             where table_schema = 'public' and table_name = 'laundry_users' and column_name = 'id'",
        )
        .select()
        .await?;

    let is_uuid = legacy
        .first()
        .and_then(|row| row.try_get::<String>("data_type").ok())
        .map(|data_type| data_type == "uuid")
        .unwrap_or(false);

    if !is_uuid {
        return Ok(());
    }

    // Lepas foreign key dulu, ubah kedua kolom, lalu pasang kembali.
    tx.query(
        "alter table laundry_user_branch_access drop constraint if exists laundry_user_branch_access_user_id_fkey",
    )
    .statement()
    .await?;

    tx.query("alter table laundry_users alter column id type text using id::text")
        .statement()
        .await?;

    tx.query("alter table laundry_user_branch_access alter column user_id type text using user_id::text")
        .statement()
        .await?;

    tx.query(
        "alter table laundry_user_branch_access \
         add constraint laundry_user_branch_access_user_id_fkey \
         foreign key (user_id) references laundry_users(id) on delete cascade",
    )
    .statement()
    .await?;

    Ok(())
}
