# LaundryOS — Rust

LaundryOS versi Rust: **laravel-rust 0.1.4**, Inertia + React 19 + TypeScript, Tailwind CSS v4 (gaya compact TypeUI), PostgreSQL 17.

## Menjalankan

```bash
docker compose up -d
cp .env.example .env    # isi APP_KEY
cargo run -- migrate --force
npm install
npm run build
cargo run -- serve --port 8002
```

Buka http://localhost:8002 — daftar akun pemilik baru lewat `/register`.

## Perintah umum

| Perintah | Fungsi |
|---|---|
| `cargo run -- migrate --force` | Jalankan migrasi |
| `cargo run -- migrate:fresh --force` | Reset database + migrasi ulang |
| `cargo test --offline --test domain` | Test aturan domain |
| `npx tsc --noEmit` | Cek tipe TypeScript |
| `npm run build` | Build aset Vite |

## Struktur

```
src/
  app.rs            bootstrap aplikasi (routing, auth, inertia)
  models/           model + enum domain (Order, OrderStatus, OrderUnit, Payment, ...)
  http/handlers/    handler per modul (orders, customers, services, inventory, finance, reports, settings, lacak)
  http/middleware/  HandleInertiaRequests, ensure_owner
  routes/           web.rs, api.rs
database/migrations/  migrasi Rust (23 tabel laundry_* + sessions/cache/jobs)
resources/js/       halaman Inertia + komponen UI compact
resources/css/      token TypeUI (dark default, aksen lime, kontrol 36px)
tests/domain.rs     test aturan domain
```

## Aturan domain yang diport

- Status pesanan maju satu tahap: `received → washing → drying → ironing → ready → completed`; `cancelled` terminal.
- Total = jumlah × harga snapshot + biaya express + biaya antar − diskon; diskon tidak boleh melebihi subtotal + biaya.
- Snapshot harga/unit disimpan di pesanan agar perubahan katalog tidak mengubah nota lama.
- Status pembayaran dihitung dari `paid_amount` terhadap `amount` (unpaid/partial/paid).
- Refund hanya untuk pesanan yang sudah dibatalkan dan tidak melebihi saldo pembayaran.

## Modul

| Modul | Rute | Keterangan |
|---|---|---|
| Auth | `/login`, `/register`, `/logout` | sesi + rate limit login |
| Ringkasan | `/` | KPI, pesanan terbaru |
| Pesanan | `/orders`, `/orders/new`, `/orders/{id}` | buat, filter, detail, riwayat status, pembayaran, batal, refund |
| Impor/ekspor pesanan | `/orders/import`, `/orders/export` | CSV maks 100 baris, anti-duplikat per hash berkas |
| Pelanggan | `/customers`, `/customers/import`, `/customers/export` | dedup nomor telepon |
| Layanan | `/services` | katalog harga + snapshot |
| Persediaan | `/inventory` | bahan + ledger mutasi |
| Resep | `/recipes` | pemakaian bahan otomatis per layanan & tahap |
| Keuangan | `/finance` | pengeluaran, tutup kasir |
| Rekonsiliasi | `/finance/reconciliation` | impor mutasi CSV, cocokkan/abaikan baris |
| Transfer cabang | `/transfers`, `/orders/{id}/transfer` | pindah pesanan + pembayaran/refund/riwayat |
| Notifikasi | `/orders/{id}/notifications` | catatan WhatsApp (tautan wa.me manual) |
| Laporan | `/reports` | rentang ≤366 hari, perbandingan periode, per metode, lintas cabang |
| Audit log | `/audit` | jejak aksi penting |
| Backup | `/settings/backup` | ekspor/pulihkan JSON (transaksional) |
| Lisensi Pro | `/license` | verifikasi Ed25519 kode `LOS1.…` |
| Pengaturan | `/settings` | profil usaha, staf |
| Lacak publik | `/lacak` | cek status pesanan tanpa login |

## Catatan port

Versi Next.js lama sudah dipindahkan ke trash (arsip: `backups/laundry-nextjs-2026-12-20.tar.gz`). Perbedaan yang diketahui: laporan memakai zona waktu `Asia/Makassar` tetap (bukan zona per cabang), rekonsiliasi belum menyarankan kandidat pembayaran otomatis di UI, dan notifikasi WhatsApp hanya mencatat riwayat tanpa tautan wa.me yang dibuat server.
