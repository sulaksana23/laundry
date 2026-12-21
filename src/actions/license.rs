use base64::Engine;
use laravel::time::Dates;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};

/// Kunci publik Ed25519 untuk memverifikasi kode aktivasi LaundryOS Pro.
/// Kunci privat pasangannya tidak pernah masuk repositori.
const DEFAULT_PUBLIC_KEY_PEM: &str = "MCowBQYDK2VwAyEAs4pmzXOjPTED79usVhuN7FKJEJ5nWDyLeXDJAAHgbYc=";

pub struct LicensePayload {
    pub name: String,
    pub email: Option<String>,
    pub plan: String,
    pub issued_at: String,
    pub expires_at: Option<String>,
}

pub enum Verification {
    Valid(LicensePayload),
    Invalid(String),
}

fn today_utc() -> String {
    laravel::now().format("%Y-%m-%d").to_string()
}

fn is_date_string(value: &str) -> bool {
    value.len() == 10
        && value.as_bytes()[4] == b'-'
        && value.as_bytes()[7] == b'-'
        && value[0..4].chars().all(|c| c.is_ascii_digit())
        && value[5..7].chars().all(|c| c.is_ascii_digit())
        && value[8..10].chars().all(|c| c.is_ascii_digit())
}

fn public_key_bytes() -> Option<Vec<u8>> {
    let pem = std::env::var("LICENSE_PUBLIC_KEY_PEM").unwrap_or_else(|_| DEFAULT_PUBLIC_KEY_PEM.to_owned());
    let body: String = pem
        .lines()
        .filter(|line| !line.starts_with("-----"))
        .collect::<Vec<_>>()
        .join("");

    base64::engine::general_purpose::STANDARD.decode(body).ok()
}

/// Verifikasi kode aktivasi berformat LOS1.<payload>.<tanda tangan>.
pub fn verify_license_key(raw_key: &str) -> Verification {
    let key = raw_key.trim();
    if key.len() > 4096 {
        return Verification::Invalid("Format kode aktivasi tidak dikenal. Periksa kembali kode yang Anda terima.".into());
    }

    let parts: Vec<&str> = key.split('.').collect();
    if parts.len() != 3 || parts[0] != "LOS1" {
        return Verification::Invalid("Format kode aktivasi tidak dikenal. Periksa kembali kode yang Anda terima.".into());
    }

    let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;
    let payload_bytes = match engine.decode(parts[1]) {
        Ok(bytes) => bytes,
        Err(_) => {
            return Verification::Invalid(
                "Isi kode aktivasi tidak dapat dibaca. Periksa kembali kode yang Anda terima.".into(),
            );
        }
    };

    let payload: serde_json::Value = match serde_json::from_slice(&payload_bytes) {
        Ok(value) => value,
        Err(_) => {
            return Verification::Invalid(
                "Isi kode aktivasi tidak dapat dibaca. Periksa kembali kode yang Anda terima.".into(),
            );
        }
    };

    let version = payload.get("v").and_then(|v| v.as_u64()).unwrap_or(0);
    let plan = payload.get("plan").and_then(|v| v.as_str()).unwrap_or("");
    let name = payload.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let issued_at = payload.get("issuedAt").and_then(|v| v.as_str()).unwrap_or("");
    let expires_at = payload.get("expiresAt").and_then(|v| v.as_str());

    if version != 1
        || plan != "pro"
        || name.chars().count() < 2
        || name.chars().count() > 120
        || !is_date_string(issued_at)
        || !(expires_at.is_none() || expires_at.is_some_and(is_date_string))
    {
        return Verification::Invalid("Isi kode aktivasi tidak valid.".into());
    }

    let Some(key_bytes) = public_key_bytes() else {
        return Verification::Invalid("Kunci publik lisensi tidak dapat dibaca.".into());
    };

    let Ok(key_array) = <[u8; 32]>::try_from(key_bytes.as_slice()) else {
        return Verification::Invalid("Kunci publik lisensi tidak valid.".into());
    };

    let Ok(verifying_key) = VerifyingKey::from_bytes(&key_array) else {
        return Verification::Invalid("Kunci publik lisensi tidak valid.".into());
    };

    let Ok(signature_bytes) = engine.decode(parts[2]) else {
        return Verification::Invalid(
            "Tanda tangan kode aktivasi tidak cocok. Kode ini tidak diterbitkan oleh Bali Tech Solution.".into(),
        );
    };

    let Ok(signature_array) = <[u8; 64]>::try_from(signature_bytes.as_slice()) else {
        return Verification::Invalid(
            "Tanda tangan kode aktivasi tidak cocok. Kode ini tidak diterbitkan oleh Bali Tech Solution.".into(),
        );
    };

    let signature = Signature::from_bytes(&signature_array);
    if verifying_key.verify(parts[1].as_bytes(), &signature).is_err() {
        return Verification::Invalid(
            "Tanda tangan kode aktivasi tidak cocok. Kode ini tidak diterbitkan oleh Bali Tech Solution.".into(),
        );
    }

    if let Some(expires) = expires_at {
        if expires < today_utc().as_str() {
            return Verification::Invalid(format!(
                "Kode aktivasi sudah kedaluwarsa pada {expires}. Perbarui dukungan Anda untuk menerima kode baru."
            ));
        }
    }

    Verification::Valid(LicensePayload {
        name: name.to_owned(),
        email: payload.get("email").and_then(|v| v.as_str()).map(|s| s.to_owned()),
        plan: plan.to_owned(),
        issued_at: issued_at.to_owned(),
        expires_at: expires_at.map(|s| s.to_owned()),
    })
}
