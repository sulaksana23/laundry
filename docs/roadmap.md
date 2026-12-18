# Roadmap

## Tahap 1 — Fondasi UI (selesai untuk MVP)

- [x] Struktur Next.js App Router dan TypeScript strict.
- [x] Dashboard, pesanan, pelanggan, layanan, persediaan, keuangan, laporan, dan pengaturan.
- [x] UI demo pesanan: pencarian, filter, buat, validasi, transisi status, dan localStorage.
- [x] Dokumentasi arsitektur, domain, API, database, keamanan, dan UI.

## Tahap 2 — Persistensi dan aturan usaha (fitur inti selesai)

- [ ] Putuskan kebijakan usaha final untuk pembulatan berat, express, diskon, pembayaran, refund, pembatalan, dan jam operasi.
- [x] Implementasikan role Pemilik/Kasir/Operator dan akses beberapa cabang.
- [x] Buat migrasi PostgreSQL awal dan seed katalog layanan sintetis.
- [x] Implementasikan repository/API pesanan untuk local development dan Preview.
- [x] Implementasikan operasi pelanggan, layanan, pembayaran, persediaan, pengeluaran, dan laporan pada Neon.
- [x] Hubungkan modul operasional tersebut ke data cabang.
- [x] Hubungkan Dashboard ke data tersimpan.
- [x] Hubungkan profil Pengaturan ke data tersimpan (migrasi 006: telepon, email, alamat cabang).

## Tahap 3 — Kesiapan operasional

- [x] Login/registrasi email-password untuk akun Pemilik dan pembatasan pesanan berdasarkan cabang sesi.
- [x] Role-based access Pemilik/Kasir/Operator, audit log tindakan utama, dan nonaktifkan staf.
- [x] Cetak nota ringkasan pesanan dari daftar.
- [x] Pagination server-side untuk daftar pesanan, pencarian, dan filter status.
- [x] Panel prioritas pesanan yang masih diproses dan targetnya hari ini atau sudah lewat.
- [x] Riwayat perubahan status pesanan dapat dilihat dari daftar pesanan.
- [x] Kabari pelanggan lewat WhatsApp (tautan wa.me) saat pesanan siap diambil.
- [x] Rate limit lintas instance untuk login, pendaftaran, tracking publik, dan verifikasi lisensi memakai Neon; fallback lokal saat DB tidak tersedia.
- [x] Endpoint health check di `/api/health`.
- [x] Impor massal pelanggan dan ekspor CSV seluruh hasil pencarian lintas halaman.
- [x] Ekspor CSV pesanan lintas halaman mengikuti filter aktif.
- [x] Notifikasi pelanggan untuk status dan pesanan siap lewat tautan wa.me, dengan template pesan, riwayat pengiriman, penandaan terkirim/gagal, dan audit (tanpa provider berbayar).
- [x] Filter periode laporan, ringkasan metode pembayaran, dan tutup kasir tunai.
- [x] Pembatalan pesanan dengan alasan dan audit; refund sebagian/penuh melalui ledger serta pengurangan pemasukan bersih.
- [x] Impor mutasi transfer/QRIS dari CSV, de-duplikasi file, usulan kecocokan yang tepat, dan konfirmasi/abaikan manual dengan audit.
- [x] Backup/restore, dengan pemulihan saldo stok sebagai saldo awal.
- [ ] Observability, aksesibilitas, dan uji end-to-end.

## Pembaruan operasional

- [x] Pesanan satu layanan dengan unit kg, pcs, atau pasang dan snapshot harga per unit.
- [x] Ledger stok bercabang untuk saldo awal, pembelian, pemakaian, dan penyesuaian beralasan.
- [x] Resep pemakaian stok otomatis per layanan dan tahap, dengan pembaruan status yang atomik serta validasi saldo cukup.
- [x] Riwayat audit pemilik untuk perubahan transaksi dan konfigurasi utama.
- [x] Filter laporan tanggal dan CSV mengikuti periode pilihan.
- [x] Biaya express/antar dan diskon per pesanan dengan validasi server.
- [x] Pemilik dapat membuat cabang dan berpindah antara cabang yang terdaftar; data operasional dibatasi ke cabang aktif.
- [x] Laporan pemilik menggabungkan jumlah pesanan dan pemasukan bersih dari cabang yang dapat diakses.
- [x] Format backup manual ikut membawa resep bahan dan tetap menerima versi backup sebelumnya.
- [x] Backup manual per cabang menyertakan resep bahan dan menerima format versi sebelumnya; tidak membutuhkan layanan penyimpanan tambahan.

## Tahap 4 — Multi-cabang dan optimasi

- [x] Ringkasan pesanan dan pendapatan per cabang pada dashboard pemilik.
- [x] Pemilik dapat memberi atau mencabut akses staf kasir/operator ke cabang tambahan; perubahan tercatat di audit.
- [x] Pemindahan pesanan antar cabang oleh pemilik: pesanan, pelanggan, pembayaran, refund, dan riwayat status ikut pindah beserta audit di kedua cabang.
- [ ] Optimasi query, indeks, caching, dan retensi berdasarkan volume nyata.

## Pembaruan 5 November 2026

- [x] Dashboard menyediakan tren 7, 30, atau 90 hari menurut tanggal lokal cabang.
- [x] Nota cetak memuat tautan halaman pelacakan publik `/lacak`.
- [x] Impor mutasi transfer/QRIS menyediakan usulan pencocokan manual tanpa mengubah ledger pembayaran.
- [x] Staf dapat diberi atau dicabut akses cabang tambahan oleh pemilik.
- [x] Katalog stok mencatat biaya rata-rata tertimbang dan laporan menampilkan estimasi HPP bahan dengan jumlah biaya yang belum lengkap.
- [x] Login, pendaftaran, tracking publik, dan verifikasi lisensi memakai rate limit Neon bersama, dengan fallback lokal saat Neon tidak tersedia.

## Pembaruan v0.17.0 — 5 November 2026

- [x] Pencarian global pesanan dan pelanggan tersedia di desktop dan ponsel, memakai sesi/cabang aktif, menunggu minimal dua karakter, dan membatasi hasil menjadi lima per jenis.
- [x] Filter pesanan target hari ini/terlambat dan lunas/belum lunas berjalan di server; filter pembayaran hanya tersedia bagi peran yang memiliki izin keuangan.
- [x] Ekspor pesanan mengikuti filter aktif, termasuk jatuh tempo dan pembayaran.
- [x] Ikon lonceng membuka ringkasan peringatan Dashboard: target terlambat/hari ini, siap diambil, stok menipis, dan tagihan belum lunas.
- [x] Ringkasan peringatan memakai data Dashboard yang sudah dimuat, sehingga tidak menambah query. Pencarian memakai satu query Neon setelah jeda input dan mengembalikan maksimal lima hasil per jenis.

## Pembaruan v0.18.0 — 5 November 2026

- [x] Daftar persediaan dapat dicari berdasarkan nama, kategori, atau satuan dan difilter untuk menampilkan stok yang mencapai batas minimum.
- [x] Ekspor CSV mengunduh daftar yang sedang difilter dari data halaman; kolom biaya rata-rata hanya tersedia bagi peran dengan izin keuangan.
- [x] Filter dan ekspor berjalan di browser tanpa menambah query database, migrasi, layanan eksternal, atau biaya provider baru.

## Pembaruan v0.19.0 — 5 November 2026

- [x] Riwayat mutasi persediaan dapat difilter menurut barang, jenis, dan rentang tanggal di zona waktu cabang.
- [x] Riwayat memakai pagination 50 baris dengan tombol sebelumnya/berikutnya dan tanpa query hitung total.

## Pembaruan v0.20.0 — 5 November 2026

- [x] Form pesanan menerima catatan operasional internal untuk kondisi cucian dan instruksi penanganan, maksimal 500 karakter.
- [x] Catatan internal dibatasi pada layar staf dan backup cabang; tidak disertakan pada halaman pelacakan publik, nota pelanggan, atau CSV pesanan.
- [x] Backup format versi 5 tetap menerima versi sebelumnya dan mengisi catatan kosong untuk pesanan lama.
- [x] Migrasi database menambahkan kolom catatan tanpa mengubah baris pesanan yang sudah ada.

## Pembaruan v0.21.0 — 5 November 2026

- [x] Impor maksimal 100 pesanan per CSV dengan pratinjau, validasi nomor pelanggan/tanggal/jumlah/layanan, dan laporan kesalahan per baris.
- [x] Harga dihitung ulang dari katalog aktif cabang; file yang sama dicegah membuat pesanan ganda melalui sidik berkas per cabang.
- [x] Setiap pesanan impor mendapat riwayat status dan audit yang sama dengan pesanan baru biasa.
- [x] Impor memakai database dan migrasi yang sudah terhubung, tanpa provider atau layanan berbayar baru.

## Pembaruan v1.0.0 — Edisi Full

- [x] Seluruh fitur Pro (ekspor laporan CSV, tutup kasir harian, backup & restore) terbuka permanen tanpa kode aktivasi.
- [x] Status edisi dikendalikan `NEXT_PUBLIC_FULL_FEATURES`; set `false` untuk kembali ke edisi gratis dengan kode aktivasi `LOS1.…`.
- [x] Halaman Pengaturan menampilkan status "Edisi Full" beserta daftar fitur yang terbuka.
- [x] `/api/health` melaporkan `version` dan `edition` (`full`/`standard`) untuk pemantauan deploy.
- [x] Nomor versi aplikasi tampil di sidebar, footer, halaman Pengaturan, dan endpoint health.

## Pembaruan v1.1.0 — Pemindahan pesanan & riwayat notifikasi

- [x] Pemilik dapat memindahkan pesanan aktif ke cabang lain yang dapat diakses; layanan dengan nama dan satuan sama harus tersedia di cabang tujuan.
- [x] Pelanggan tujuan dibuat atau digabung berdasarkan nomor telepon di cabang tujuan; pemakaian bahan yang sudah tercatat tetap di cabang asal.
- [x] Semua pembayaran, refund, dan riwayat status pesanan ikut berpindah cabang; audit `order.transferred_out` dan `order.transferred_in` tercatat di masing-masing cabang.
- [x] Staf dengan izin `orders:notify` dapat menyusun pesan siap diambil/perubahan status/bebas, membuka tautan WhatsApp, dan mencatat riwayat notifikasi (`queued`, `sent`, `failed`) dengan audit `order.notified`.
- [x] Migrasi `017_order_transfer_notifications.sql` menambah tabel `laundry_order_transfers` dan `laundry_order_notifications` beserta indeksnya.
- [x] Pengujian unit untuk template pesan, tautan WhatsApp, izin peran, pemindahan pesanan, dan riwayat notifikasi.

## Pekerjaan yang masih perlu keputusan atau verifikasi

- Tetapkan kebijakan operasional final untuk pembulatan berat, express, diskon, pembayaran, refund, pembatalan, dan jam usaha sebelum dipakai sebagai aturan baku.
- Pilih provider notifikasi hanya jika usaha siap menanggung biaya dan mengelola persetujuan pelanggan.
- Lanjutkan uji end-to-end untuk alur pesanan, pembayaran, pemulihan backup, dan pembatasan cabang; audit kode saja tidak membuktikan aplikasi bebas bug.
- Pantau pemakaian kuota Neon/Vercel dan optimasi query berdasarkan volume nyata sebelum menambah cache, observability eksternal, atau job terjadwal.

Pembaruan ini tidak menambah layanan berbayar, penyimpanan file eksternal, atau job Cron. Impor CSV menggunakan kuota database yang sudah terhubung, dibatasi 100 baris per berkas; HPP tetap estimasi bahan dan tidak mengikutsertakan biaya selain pemakaian persediaan.
