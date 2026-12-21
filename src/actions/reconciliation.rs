use crate::actions::csv::parse_csv;
use crate::models::PaymentMethod;

pub const MAX_FILE_LENGTH: usize = 1_000_000;
pub const MAX_ROWS: usize = 1_000;

pub struct ParsedRow {
    pub line_number: usize,
    pub transaction_local: String,
    pub amount: i64,
    pub method: PaymentMethod,
    pub reference: String,
    pub description: String,
}

pub struct ParseResult {
    pub rows: Vec<ParsedRow>,
    pub skipped_rows: usize,
}

fn parse_local_timestamp(value: &str) -> Option<String> {
    let trimmed = value.trim();
    let (date_part, time_part) = match trimmed.split_once([' ', 'T']) {
        Some((date, time)) => (date, Some(time)),
        None => (trimmed, None),
    };

    if date_part.len() != 10 {
        return None;
    }
    let bytes = date_part.as_bytes();
    if bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let year: u32 = date_part[0..4].parse().ok()?;
    let month: u32 = date_part[5..7].parse().ok()?;
    let day: u32 = date_part[8..10].parse().ok()?;
    if !(1..=12).contains(&month) || day == 0 || day > 31 {
        return None;
    }
    let _ = year;

    let (hours, minutes, seconds) = match time_part {
        Some(time) => {
            let parts: Vec<&str> = time.split(':').collect();
            if parts.len() < 2 {
                return None;
            }
            let h: u32 = parts[0].parse().ok()?;
            let m: u32 = parts[1].parse().ok()?;
            let s: u32 = parts.get(2).and_then(|v| v.parse().ok()).unwrap_or(0);
            if h > 23 || m > 59 || s > 59 {
                return None;
            }
            (h, m, s)
        }
        None => (0, 0, 0),
    };

    Some(format!(
        "{date_part}T{hours:02}:{minutes:02}:{seconds:02}+08:00"
    ))
}

fn normalize_header(header: &str) -> String {
    header
        .trim()
        .to_lowercase()
        .replace([' ', '-'], "_")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect()
}

fn column_index(headers: &[String], aliases: &[&str]) -> Option<usize> {
    headers.iter().position(|header| aliases.contains(&header.as_str()))
}

pub fn parse_reconciliation_csv(text: &str) -> Result<ParseResult, String> {
    if text.len() > MAX_FILE_LENGTH {
        return Err("Berkas CSV terlalu besar (maksimal 1 MB).".into());
    }

    let parsed = parse_csv(text);
    if parsed.rows.is_empty() {
        return Err("CSV harus berisi judul kolom dan minimal satu baris transaksi.".into());
    }
    if parsed.rows.len() > MAX_ROWS {
        return Err("Maksimal 1.000 baris transaksi per impor.".into());
    }

    let headers: Vec<String> = parsed.headers.iter().map(|h| normalize_header(h)).collect();

    let date_index = column_index(
        &headers,
        &["tanggal", "date", "datetime", "waktu", "tanggal_transaksi"],
    );
    let amount_index = column_index(&headers, &["nominal", "jumlah", "amount", "nilai"]);
    let method_index = column_index(&headers, &["metode", "method", "channel"]);
    let reference_index = column_index(
        &headers,
        &["referensi", "reference", "ref", "id_transaksi", "transaction_id"],
    );
    let description_index = column_index(&headers, &["keterangan", "description", "deskripsi", "memo"]);

    let (Some(date_index), Some(amount_index), Some(method_index)) =
        (date_index, amount_index, method_index)
    else {
        return Err(
            "Kolom wajib: tanggal, nominal (angka Rupiah tanpa titik/koma), dan metode (transfer/qris)."
                .into(),
        );
    };

    let mut rows = Vec::new();
    let mut skipped_rows = 0usize;

    for (index, cells) in parsed.rows.iter().enumerate() {
        let line_number = index + 2;
        let date_cell = cells.get(date_index).map(|v| v.as_str()).unwrap_or("");
        let amount_cell = cells
            .get(amount_index)
            .map(|v| v.chars().filter(|c| !c.is_whitespace()).collect::<String>())
            .unwrap_or_default();
        let method_cell = cells
            .get(method_index)
            .map(|v| v.trim().to_lowercase())
            .unwrap_or_default();

        let Some(timestamp) = parse_local_timestamp(date_cell) else {
            return Err(format!(
                "Baris {line_number}: tanggal harus YYYY-MM-DD (boleh ditambah jam) dan nominal harus bilangan Rupiah bulat."
            ));
        };

        let amount: i64 = match amount_cell.parse() {
            Ok(value) => value,
            Err(_) => {
                return Err(format!(
                    "Baris {line_number}: tanggal harus YYYY-MM-DD (boleh ditambah jam) dan nominal harus bilangan Rupiah bulat."
                ));
            }
        };

        let method = match method_cell.as_str() {
            "transfer" | "bank transfer" => Some(PaymentMethod::Transfer),
            "qris" => Some(PaymentMethod::Qris),
            _ => None,
        };

        if amount <= 0 || method.is_none() {
            skipped_rows += 1;
            continue;
        }

        let reference = reference_index
            .and_then(|i| cells.get(i))
            .map(|v| v.trim().to_owned())
            .unwrap_or_default();
        let description = description_index
            .and_then(|i| cells.get(i))
            .map(|v| v.trim().to_owned())
            .unwrap_or_default();

        if reference.chars().count() > 160 || description.chars().count() > 250 {
            return Err(format!(
                "Baris {line_number}: referensi maksimal 160 karakter dan keterangan 250 karakter."
            ));
        }

        rows.push(ParsedRow {
            line_number,
            transaction_local: timestamp,
            amount,
            method: method.unwrap(),
            reference,
            description,
        });
    }

    if rows.is_empty() {
        return Err("Tidak ada transaksi transfer/QRIS positif yang dapat diimpor.".into());
    }

    Ok(ParseResult { rows, skipped_rows })
}
