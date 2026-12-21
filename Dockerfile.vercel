# LaundryOS — Rust (laravel-rust + Inertia/React + Tailwind)
# Image ini dipakai Vercel Container preset: build Rust + aset Vite,
# lalu jalankan server di port 80.

FROM node:22-bookworm-slim AS assets
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci --no-audit --no-fund
COPY resources resources
COPY public public
COPY vite.config.ts tsconfig.json ./
RUN npm run build

FROM rust:1.100-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY src src
COPY database database
COPY resources resources
COPY public public
RUN cargo build --release

FROM debian:bookworm-slim AS runtime
WORKDIR /app
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/laundry-rust /usr/local/bin/laundry-rust
COPY --from=assets /app/public ./public
COPY --from=builder /app/resources ./resources
COPY --from=builder /app/database ./database
COPY docker-entrypoint.sh /usr/local/bin/docker-entrypoint.sh
RUN chmod +x /usr/local/bin/docker-entrypoint.sh

ENV SERVER_HOST=0.0.0.0
ENV SERVER_PORT=80
ENV APP_ENV=production
ENV APP_DEBUG=false
ENV LOG_CHANNEL=stderr
ENV RUN_MIGRATIONS=true

EXPOSE 80

ENTRYPOINT ["docker-entrypoint.sh"]
CMD ["laundry-rust", "serve"]
