# syntax=docker/dockerfile:1.7
# Production image for self-hosting CareerDocket. Laravel Cloud builds from source instead.

FROM node:24-bookworm-slim AS assets
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
RUN npm run build

FROM rust:1.99-bookworm AS binary
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs rustfmt.toml ./
COPY .cargo ./.cargo
COPY src ./src
COPY database ./database
COPY resources/views ./resources/views
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked && cp target/release/careerdocket /usr/local/bin/careerdocket

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates tzdata \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --home-dir /app --shell /usr/sbin/nologin careerdocket
WORKDIR /app
COPY --from=binary /usr/local/bin/careerdocket /usr/local/bin/careerdocket
COPY --from=assets /app/public ./public
COPY public/favicon.ico ./public/favicon.ico
COPY public/images ./public/images
COPY resources/views ./resources/views
RUN mkdir -p storage/app storage/logs && chown -R careerdocket:careerdocket storage
USER careerdocket
ENV APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    LOG_CHANNEL=stderr
EXPOSE 8000
CMD ["careerdocket"]
