#!/bin/sh
# Entrypoint container: jalankan migrasi lalu serve.
# APP_KEY diturunkan otomatis oleh binary dari DATABASE_URL bila tidak diset.
set -e

# Migrasi dijalankan saat start. Kalau database belum siap, server tetap
# dicoba start supaya /up masih bisa dijawab.
if [ "${RUN_MIGRATIONS:-true}" = "true" ]; then
    laundry-rust migrate --force || echo "migrate gagal; lanjut start server" >&2
fi

exec laundry-rust serve
