<div align="center">

# LaundryOS

**Sistem operasional laundry: pesanan, pelanggan, persediaan, keuangan, dan laporan dalam satu aplikasi.**

[![Rust](https://img.shields.io/badge/Rust-1.99-dea584?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![laravel-rust](https://img.shields.io/badge/laravel--rust-0.1.4-ff2d20?logo=laravel&logoColor=white)](https://laravel.com/rust)
[![React](https://img.shields.io/badge/React-19-61dafb?logo=react&logoColor=white)](https://react.dev/)
[![Tailwind](https://img.shields.io/badge/Tailwind_CSS-v4-38bdf8?logo=tailwindcss&logoColor=white)](https://tailwindcss.com/)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-17-4169e1?logo=postgresql&logoColor=white)](https://www.postgresql.org/)
![License](https://img.shields.io/badge/License-MIT-16a34a)

</div>

![Tampilan workspace LaundryOS](./public/readme-preview.svg)

## Daftar isi

- [Fitur](#fitur)
- [Arsitektur](#arsitektur)
- [Alur utama](#alur-utama)
- [Teknologi](#teknologi)
- [Memulai](#memulai)
- [Perintah umum](#perintah-umum)
- [Struktur proyek](#struktur-proyek)
- [Aturan domain](#aturan-domain)
- [Modul dan rute](#modul-dan-rute)
- [Pengujian](#pengujian)
- [Catatan](#catatan)

---

## Fitur

![Cakupan fitur](./public/readme-feature-overview.svg)

| Modul | Yang bisa dilakukan |
| --- | --- |
| **Pesanan** | Terima cucian per kg/pcs/pasang, hitung total dengan biaya express/antar dan diskon, majukan status satu tahap, catat pembayaran penuh/sebagian, batalkan dengan alasan, catat refund, cetak nota, cari dan filter |
| **Pelanggan** | Data kontak dengan dedup nomor per cabang, riwayat transaksi, impor/ekspor CSV |
| **Layanan** | Katalog harga per satuan, durasi pengerjaan, aktif/nonaktif; harga di-snapshot ke pesanan agar nota lama tidak berubah |
| **Persediaan** | Bahan operasional, ledger mutasi (saldo awal, pembelian, pemakaian, penyesuaian), peringatan stok menipis |
| **Resep** | Pemakaian bahan otomatis per layanan dan tahap; stok ditahan bila tidak cukup |
| **Keuangan** | Pengeluaran operasional, tutup kasir harian, rekonsiliasi mutasi transfer/QRIS dari CSV |
| **Transfer cabang** | Pindahkan pesanan beserta pembayaran, refund, dan riwayat ke cabang lain |
| **Notifikasi** | Catat pesan WhatsApp yang dikirim ke pelanggan, tandai terkirim |
| **Laporan** | Rentang tanggal ≤366 hari, perbandingan periode sebelumnya, penerimaan per metode, rekap lintas cabang |
| **Audit log** | Jejak aksi penting: status pesanan, pemakaian bahan, transfer, impor, rekonsiliasi, backup |
| **Backup** | Ekspor dan pulihkan data operasional cabang dalam JSON (transaksional) |
| **Lisensi Pro** | Verifikasi kode aktivasi `LOS1.…` dengan tanda tangan Ed25519 |
| **Lacak publik** | Halaman `/lacak` untuk pelanggan mengecek status tanpa login |

## Arsitektur

![Arsitektur sistem](./docs/flowcharts/arsitektur-sistem.svg)

Modular monolith: satu proses Rust melayani halaman Inertia dan API, dengan PostgreSQL sebagai satu-satunya penyimpanan. Tidak ada layanan terpisah, tidak ada cron, tidak ada gateway pembayaran.

| Lapisan | Tanggung jawab |
| --- | --- |
| `src/routes` | Definisi rute web dan API |
| `src/http/handlers` | Handler per modul: validasi input, cek izin, panggil aksi, kembalikan halaman Inertia |
| `src/http/middleware` | `HandleInertiaRequests` (props bersama), `ensure_owner` |
| `src/models` | Model tabel + enum domain (`OrderStatus`, `OrderUnit`, `PaymentMethod`, …) |
| `src/actions` | Logika lintas modul: audit, persediaan (resep), CSV, impor, rekonsiliasi, backup, lisensi |
| `resources/js` | Halaman Inertia + komponen UI compact (token TypeUI) |
| `database/migrations` | Migrasi Rust: 23 tabel `laundry_*` + sessions/cache/jobs |

## Alur utama

### Status pesanan

![Alur status pesanan](./docs/flowcharts/alur-status-pesanan.svg)

Status hanya maju satu tahap. `completed` dan `cancelled` bersifat terminal: tidak bisa dilanjutkan atau dibatalkan lagi. Setiap perubahan tercatat di riwayat status dan audit log.

### Pemakaian bahan otomatis

![Alur resep persediaan](./docs/flowcharts/alur-resep-persediaan.svg)

Resep diatur pemilik per layanan dan tahap. Saat status maju ke tahap yang punya resep, stok dikurangi dan mutasi dicatat dalam satu langkah. Bila salah satu bahan tidak cukup, status tidak berubah.

### Lacak pesanan publik

![Alur lacak publik](./docs/flowcharts/alur-lacak-publik.svg)

Halaman `/lacak` tidak butuh login. Pelanggan memasukkan kode pesanan; yang tampil hanya status, layanan, dan estimasi selesai. Catatan internal tidak pernah ikut ditampilkan.

## Teknologi

| Lapisan | Pilihan |
| --- | --- |
| Backend | [`laravel-rust`](https://laravel.com/rust) 0.1.4 (routing, auth sesi, model, migrasi, validasi, Inertia) |
| Frontend | Inertia + React 19 + TypeScript + Vite |
| Styling | Tailwind CSS v4, token TypeUI: tema gelap default, aksen lime `#c5f36b`, kontrol 36px, tabel rapat |
| Database | PostgreSQL 17 (docker compose) |
| Kriptografi | Ed25519 untuk lisensi, SHA-256 untuk hash berkas impor |
| Test | `cargo test` untuk aturan domain |

## Memulai

### Prasyarat

- Rust stable dan Cargo
- Node.js 22+
- Docker dan Docker Compose (PostgreSQL)

### Instalasi

```bash
git clone https://github.com/sulaksana23/laundry.git
cd laundry

# 1. Database
docker compose up -d

# 2. Konfigurasi
cp .env.example .env
# isi APP_KEY dengan: openssl rand -base64 32

# 3. Migrasi
cargo run -- migrate --force

# 4. Aset frontend
npm install
npm run build

# 5. Jalankan
cargo run -- serve --port 8002
```

Buka <http://localhost:8002>, lalu daftar akun pemilik baru lewat `/register`.

### Pengembangan

```bash
npm run dev          # server + Vite dev server bersamaan
```

## Perintah umum

| Perintah | Fungsi |
| --- | --- |
| `cargo run -- migrate --force` | Jalankan migrasi |
| `cargo run -- migrate:fresh --force` | Reset database + migrasi ulang |
| `cargo run -- serve --port 8002` | Jalankan server |
| `cargo test --offline --test domain` | Test aturan domain |
| `cargo check` | Cek kompilasi |
| `npx tsc --noEmit` | Cek tipe TypeScript |
| `npm run build` | Build aset Vite |

## Struktur proyek

```
laundry/
├── src/
│   ├── main.rs              titik masuk + global allocator
│   ├── app.rs               bootstrap: routing, auth, inertia, middleware
│   ├── lib.rs               modul publik
│   ├── models/              model + enum domain
│   ├── http/
│   │   ├── handlers/        handler per modul (orders, customers, services, …)
│   │   └── middleware/      HandleInertiaRequests, ensure_owner
│   ├── routes/              web.rs, api.rs
│   ├── actions/             audit, persediaan, csv, impor, rekonsiliasi, backup, lisensi
│   ├── config/              database, cors, services
│   └── testing.rs           helper test
├── database/
│   ├── migrations/          migrasi Rust (23 tabel laundry_* + sessions/cache/jobs)
│   └── seeders/
├── resources/
│   ├── js/                  halaman Inertia, layout, komponen UI, tipe
│   ├── css/app.css          token TypeUI (dark default, aksen lime)
│   └── views/app.html       template Inertia
├── public/
│   ├── build/               hasil build Vite
│   └── *.svg                ilustrasi README
├── docs/flowcharts/         diagram arsitektur & alur
├── tests/domain.rs          test aturan domain
├── docker-compose.yml       PostgreSQL 17
└── Cargo.toml
```

## Aturan domain

- **Transisi status**: `received → washing → drying → ironing → ready → completed`, dengan `cancelled` sebagai terminal. Hanya maju satu tahap.
- **Total tagihan**: `jumlah × harga snapshot + biaya express + biaya antar − diskon`. Diskon tidak boleh melebihi subtotal ditambah biaya tambahan.
- **Snapshot harga**: pesanan menyimpan `unit_price_snapshot`, `service_name_snapshot`, `unit`, dan `quantity`, sehingga perubahan katalog tidak mengubah nota lama.
- **Status pembayaran**: dihitung dari `paid_amount` terhadap `amount` → `unpaid` / `partial` / `paid`.
- **Refund**: hanya untuk pesanan yang sudah dibatalkan, tidak melebihi saldo pembayaran bersih, wajib alasan 3–300 karakter.
- **Resep persediaan**: jumlah per satuan layanan dibulatkan ke atas ke 0,001 satuan stok; pemakaian dicatat sebagai mutasi dengan `order_id`.
- **Pembulatan berat**: pesanan per kg dibulatkan ke Rupiah terdekat; pcs/pasang menerima jumlah bulat.

## Modul dan rute

| Modul | Rute | Keterangan |
| --- | --- | --- |
| Auth | `/login`, `/register`, `/logout` | sesi + rate limit login |
| Ringkasan | `/` | KPI, pesanan terbaru |
| Pesanan | `/orders`, `/orders/new`, `/orders/{id}` | buat, filter, detail, riwayat status, pembayaran, batal, refund |
| Impor/ekspor pesanan | `/orders/import`, `/orders/export` | CSV maks 100 baris, anti-duplikat per hash SHA-256 |
| Pelanggan | `/customers`, `/customers/import`, `/customers/export` | dedup nomor telepon |
| Layanan | `/services` | katalog harga + snapshot |
| Persediaan | `/inventory` | bahan + ledger mutasi |
| Resep | `/recipes` | pemakaian bahan otomatis per layanan & tahap |
| Keuangan | `/finance` | pengeluaran, tutup kasir |
| Rekonsiliasi | `/finance/reconciliation` | impor mutasi CSV, cocokkan/abaikan baris |
| Transfer cabang | `/transfers`, `/orders/{id}/transfer` | pindah pesanan + pembayaran/refund/riwayat |
| Notifikasi | `/orders/{id}/notifications` | catatan WhatsApp |
| Laporan | `/reports` | rentang ≤366 hari, perbandingan periode, per metode, lintas cabang |
| Audit log | `/audit` | jejak aksi penting |
| Backup | `/settings/backup` | ekspor/pulihkan JSON (transaksional) |
| Lisensi Pro | `/license` | verifikasi Ed25519 kode `LOS1.…` |
| Pengaturan | `/settings` | profil usaha, staf |
| Lacak publik | `/lacak` | cek status pesanan tanpa login |

## Pengujian

```bash
cargo test --offline --test domain
```

Menguji aturan domain: transisi status satu tahap, status terminal, perhitungan total dengan pembulatan, batas diskon, status pembayaran, dan label berbahasa Indonesia.

## Catatan

- Versi Next.js lama sudah dipindahkan ke trash (arsip: `backups/laundry-nextjs-2026-12-20.tar.gz`); riwayatnya tetap ada di commit sebelum `7284642`.
- Perbedaan yang diketahui dari versi Next.js: laporan memakai zona waktu `Asia/Makassar` tetap (bukan zona per cabang), rekonsiliasi belum menyarankan kandidat pembayaran otomatis di UI, dan notifikasi WhatsApp hanya mencatat riwayat tanpa tautan wa.me yang dibuat server.
- Lisensi: MIT (lihat berkas lisensi di riwayat repo).
