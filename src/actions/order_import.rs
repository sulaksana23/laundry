use laravel::numeric::Decimal;

use crate::actions::csv::parse_csv;
use crate::models::{OrderUnit, ServiceUnit};

pub const MAX_ORDER_IMPORT_ROWS: usize = 100;

pub struct ImportService {
    pub id: String,
    pub name: String,
    pub unit: ServiceUnit,
    pub price: i64,
}

pub struct ImportRowError {
    pub row: usize,
    pub message: String,
}

pub struct ImportCandidate {
    pub row: usize,
    pub customer_name: String,
    pub customer_phone: String,
    pub service_id: String,
    pub service_name: String,
    pub quantity: Decimal,
    pub unit: OrderUnit,
    pub unit_price: i64,
    pub amount: i64,
    pub due_at: String,
    pub express_fee: i64,
    pub delivery_fee: i64,
    pub discount_amount: i64,
    pub internal_note: String,
}

pub struct ImportAnalysis {
    pub total_rows: usize,
    pub valid: Vec<ImportCandidate>,
    pub errors: Vec<ImportRowError>,
    pub fatal_error: Option<String>,
}

const NAME_HEADERS: [&str; 4] = ["nama", "nama pelanggan", "customer", "customer_name"];
const PHONE_HEADERS: [&str; 9] = [
    "no_hp", "no hp", "nomor hp", "telepon", "nomor telepon", "phone", "hp", "whatsapp", "wa",
];
const SERVICE_HEADERS: [&str; 4] = ["layanan", "service", "nama layanan", "service_name"];
const QUANTITY_HEADERS: [&str; 5] = ["jumlah", "quantity", "berat", "berat kg", "qty"];
const DUE_HEADERS: [&str; 5] = [
    "target_selesai",
    "target selesai",
    "tanggal selesai",
    "due_at",
    "jatuh tempo",
];
const EXPRESS_HEADERS: [&str; 3] = ["biaya_express", "biaya express", "express_fee"];
const DELIVERY_HEADERS: [&str; 3] = ["biaya_antar", "biaya antar", "delivery_fee"];
const DISCOUNT_HEADERS: [&str; 3] = ["diskon", "discount", "discount_amount"];
const NOTE_HEADERS: [&str; 4] = ["catatan_internal", "catatan internal", "internal_note", "catatan"];

fn find_header(headers: &[String], aliases: &[&str]) -> Option<usize> {
    headers
        .iter()
        .position(|header| aliases.contains(&header.as_str()))
}

fn whole_rupiah(raw: &str) -> Option<i64> {
    let trimmed = raw.trim();
    let without_prefix = trimmed
        .strip_prefix("Rp")
        .or_else(|| trimmed.strip_prefix("rp"))
        .unwrap_or(trimmed)
        .trim();
    let value: String = without_prefix.chars().filter(|c| !c.is_whitespace()).collect();

    if value.is_empty() {
        return Some(0);
    }

    if value.chars().all(|c| c.is_ascii_digit()) {
        return value.parse::<i64>().ok();
    }

    // Format ribuan Indonesia: 10.000
    let parts: Vec<&str> = value.split('.').collect();
    if parts.len() > 1
        && parts[0].len() <= 3
        && !parts[0].is_empty()
        && parts.iter().all(|part| part.len() == 3 && part.chars().all(|c| c.is_ascii_digit()))
    {
        let digits: String = parts.concat();
        return digits.parse::<i64>().ok();
    }

    None
}

fn valid_date(value: &str) -> bool {
    if value.len() != 10 {
        return false;
    }
    let bytes = value.as_bytes();
    if bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let year: u32 = match value[0..4].parse() {
        Ok(v) => v,
        Err(_) => return false,
    };
    let month: u32 = match value[5..7].parse() {
        Ok(v) => v,
        Err(_) => return false,
    };
    let day: u32 = match value[8..10].parse() {
        Ok(v) => v,
        Err(_) => return false,
    };

    if !(1..=12).contains(&month) || day == 0 {
        return false;
    }

    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if leap {
                29
            } else {
                28
            }
        }
        _ => return false,
    };

    day <= max_day
}

fn normalize_phone(raw: &str) -> String {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if let Some(rest) = digits.strip_prefix("62") {
        format!("0{rest}")
    } else if digits.starts_with('0') {
        digits
    } else if digits.is_empty() {
        String::new()
    } else {
        format!("0{digits}")
    }
}

fn valid_phone(raw: &str) -> bool {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    (8..=15).contains(&digits.len())
}

fn service_unit_to_order_unit(unit: ServiceUnit) -> OrderUnit {
    match unit {
        ServiceUnit::Kg => OrderUnit::Kg,
        ServiceUnit::Pcs => OrderUnit::Pcs,
        ServiceUnit::Pasang => OrderUnit::Pasang,
    }
}

pub fn analyze_order_csv(csv_text: &str, services: &[ImportService]) -> ImportAnalysis {
    let parsed = parse_csv(csv_text);

    let name_col = find_header(&parsed.headers, &NAME_HEADERS);
    let phone_col = find_header(&parsed.headers, &PHONE_HEADERS);
    let service_col = find_header(&parsed.headers, &SERVICE_HEADERS);
    let quantity_col = find_header(&parsed.headers, &QUANTITY_HEADERS);
    let due_col = find_header(&parsed.headers, &DUE_HEADERS);

    let missing: Vec<&str> = [
        ("nama", name_col),
        ("no_hp", phone_col),
        ("layanan", service_col),
        ("jumlah", quantity_col),
        ("target_selesai", due_col),
    ]
    .iter()
    .filter(|(_, col)| col.is_none())
    .map(|(label, _)| *label)
    .collect();

    if parsed.headers.is_empty() || !missing.is_empty() {
        return ImportAnalysis {
            total_rows: 0,
            valid: Vec::new(),
            errors: Vec::new(),
            fatal_error: Some(format!(
                "Kolom wajib tidak ditemukan: {}. Unduh contoh format untuk melihat susunan kolom.",
                missing.join(", ")
            )),
        };
    }

    if parsed.rows.len() > MAX_ORDER_IMPORT_ROWS {
        return ImportAnalysis {
            total_rows: parsed.rows.len(),
            valid: Vec::new(),
            errors: Vec::new(),
            fatal_error: Some(format!(
                "Berkas berisi {} baris; batas sekali impor adalah {} baris.",
                parsed.rows.len(),
                MAX_ORDER_IMPORT_ROWS
            )),
        };
    }

    let express_col = find_header(&parsed.headers, &EXPRESS_HEADERS);
    let delivery_col = find_header(&parsed.headers, &DELIVERY_HEADERS);
    let discount_col = find_header(&parsed.headers, &DISCOUNT_HEADERS);
    let note_col = find_header(&parsed.headers, &NOTE_HEADERS);

    let mut valid = Vec::new();
    let mut errors = Vec::new();

    for (index, cells) in parsed.rows.iter().enumerate() {
        let row = index + 2;
        let cell = |col: Option<usize>| -> String {
            col.and_then(|c| cells.get(c))
                .map(|value| value.trim().to_owned())
                .unwrap_or_default()
        };

        let customer_name = cell(name_col).split_whitespace().collect::<Vec<_>>().join(" ");
        let raw_phone = cell(phone_col);
        let service_name = cell(service_col);
        let quantity_text = cell(quantity_col);
        let due_at = cell(due_col);
        let express_fee = whole_rupiah(&cell(express_col));
        let delivery_fee = whole_rupiah(&cell(delivery_col));
        let discount_amount = whole_rupiah(&cell(discount_col));
        let internal_note = cell(note_col);

        if customer_name.chars().count() < 2 || customer_name.chars().count() > 100 {
            errors.push(ImportRowError {
                row,
                message: "Nama pelanggan harus 2–100 karakter.".into(),
            });
            continue;
        }
        if !valid_phone(&raw_phone) {
            errors.push(ImportRowError {
                row,
                message: "Nomor HP tidak valid.".into(),
            });
            continue;
        }
        if service_name.is_empty() {
            errors.push(ImportRowError {
                row,
                message: "Nama layanan wajib diisi.".into(),
            });
            continue;
        }
        if quantity_text.is_empty() {
            errors.push(ImportRowError {
                row,
                message: "Jumlah atau berat wajib diisi.".into(),
            });
            continue;
        }
        if !valid_date(&due_at) {
            errors.push(ImportRowError {
                row,
                message: "Target selesai harus berupa tanggal valid dengan format YYYY-MM-DD.".into(),
            });
            continue;
        }
        let (Some(express_fee), Some(delivery_fee), Some(discount_amount)) =
            (express_fee, delivery_fee, discount_amount)
        else {
            errors.push(ImportRowError {
                row,
                message: "Biaya dan diskon harus berupa Rupiah bulat, misalnya 10000 atau 10.000.".into(),
            });
            continue;
        };
        if internal_note.chars().count() > 500 {
            errors.push(ImportRowError {
                row,
                message: "Catatan internal maksimal 500 karakter.".into(),
            });
            continue;
        }

        let quantity_value = quantity_text.replace(',', ".");
        let quantity_number: f64 = match quantity_value.parse() {
            Ok(value) => value,
            Err(_) => {
                errors.push(ImportRowError {
                    row,
                    message: "Jumlah harus lebih dari 0 dan maksimal 100.000.".into(),
                });
                continue;
            }
        };
        if !quantity_number.is_finite() || quantity_number <= 0.0 || quantity_number > 100_000.0 {
            errors.push(ImportRowError {
                row,
                message: "Jumlah harus lebih dari 0 dan maksimal 100.000.".into(),
            });
            continue;
        }

        let matches: Vec<&ImportService> = services
            .iter()
            .filter(|service| service.name.to_lowercase() == service_name.to_lowercase())
            .collect();

        if matches.len() != 1 {
            errors.push(ImportRowError {
                row,
                message: if matches.is_empty() {
                    format!("Layanan “{service_name}” tidak ditemukan atau tidak aktif di cabang ini.")
                } else {
                    format!("Nama layanan “{service_name}” tidak unik; periksa katalog layanan.")
                },
            });
            continue;
        }

        let service = matches[0];
        if service.price < 0 {
            errors.push(ImportRowError {
                row,
                message: format!("Harga layanan “{service_name}” tidak valid."),
            });
            continue;
        }

        if service.unit != ServiceUnit::Kg && quantity_number.fract() != 0.0 {
            errors.push(ImportRowError {
                row,
                message: "Jumlah untuk layanan pcs atau pasang harus bilangan bulat.".into(),
            });
            continue;
        }

        if service.unit == ServiceUnit::Kg && (quantity_number * 100.0 - (quantity_number * 100.0).round()).abs() > 1e-8 {
            errors.push(ImportRowError {
                row,
                message: "Berat maksimal dua angka desimal.".into(),
            });
            continue;
        }

        let base_amount = if service.unit == ServiceUnit::Kg {
            (quantity_number * service.price as f64).round() as i64
        } else {
            quantity_number as i64 * service.price
        };
        let amount = base_amount + express_fee + delivery_fee - discount_amount;

        if discount_amount > base_amount + express_fee + delivery_fee {
            errors.push(ImportRowError {
                row,
                message: "Diskon tidak boleh melebihi subtotal pesanan.".into(),
            });
            continue;
        }

        let quantity = match Decimal::try_from(quantity_number) {
            Ok(value) => value,
            Err(_) => {
                errors.push(ImportRowError {
                    row,
                    message: "Jumlah tidak valid.".into(),
                });
                continue;
            }
        };

        valid.push(ImportCandidate {
            row,
            customer_name,
            customer_phone: normalize_phone(&raw_phone),
            service_id: service.id.clone(),
            service_name: service.name.clone(),
            quantity,
            unit: service_unit_to_order_unit(service.unit),
            unit_price: service.price,
            amount,
            due_at,
            express_fee,
            delivery_fee,
            discount_amount,
            internal_note,
        });
    }

    ImportAnalysis {
        total_rows: parsed.rows.len(),
        valid,
        errors,
        fatal_error: None,
    }
}
