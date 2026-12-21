use laravel::db::AnyTransaction;

/// Akun pemilik utama (Bali Tech Solution). Dibuat sekali saat migrasi;
/// kalau emailnya sudah ada, tidak ada yang diubah.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    const EMAIL: &str = "balitechsolution1@gmail.com";
    const BRANCH_ID: &str = "bali-tech-solution";
    // bcrypt hash untuk password yang ditetapkan pemilik akun.
    const PASSWORD_HASH: &str = "$2y$12$8NGWzYr3yeMJyT9ceglfjupICSKxQeC33HnH7VB7gAm4qmiVoC.dG";

    let existing = tx
        .query("select id from laundry_users where lower(email) = $1 limit 1")
        .bind(EMAIL)
        .select()
        .await?;

    if !existing.is_empty() {
        return Ok(());
    }

    tx.query(
        "insert into laundry_branches (id, name, timezone) values ($1, $2, 'Asia/Makassar') \
         on conflict (id) do nothing",
    )
    .bind(BRANCH_ID)
    .bind("Bali Tech Solution")
    .insert()
    .await?;

    tx.query(
        "insert into laundry_users (id, branch_id, full_name, email, password_hash, role, is_active, session_version) \
         values ($1, $2, $3, $4, $5, 'owner', true, 0) \
         on conflict (id) do nothing",
    )
    .bind(laravel::str::uuid().to_string())
    .bind(BRANCH_ID)
    .bind("Bali Tech Solution")
    .bind(EMAIL)
    .bind(PASSWORD_HASH)
    .insert()
    .await?;

    Ok(())
}
