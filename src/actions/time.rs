use laravel::time::civil::Date;

/// Zona waktu default cabang untuk perhitungan tanggal lokal.
pub const BRANCH_TIMEZONE: &str = "Asia/Makassar";

/// Tanggal hari ini menurut zona waktu cabang.
pub fn today_local() -> Date {
    laravel::now()
        .in_tz(BRANCH_TIMEZONE)
        .map(|zoned| zoned.date())
        .unwrap_or_else(|_| laravel::now().date())
}

/// Tanggal lokal cabang untuk sebuah timestamp.
pub fn local_date(timestamp: laravel::time::Timestamp) -> Date {
    timestamp
        .in_tz(BRANCH_TIMEZONE)
        .map(|zoned| zoned.date())
        .unwrap_or_else(|_| today_local())
}
