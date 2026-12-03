# syntax=docker/dockerfile:1

FROM node:24-trixie-slim AS assets
WORKDIR /app
COPY package.json package-lock.json ./
RUN --mount=type=cache,target=/root/.npm npm ci
COPY vite.config.ts tsconfig.json ./
COPY public ./public
COPY resources ./resources
RUN npm run build

FROM rust:1.100-slim-trixie AS server
WORKDIR /app
# Keep build output in the cached target directory instead of the shared one in .cargo/config.toml...
ENV CARGO_BUILD_BUILD_DIR=/app/target
COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo ./.cargo
COPY database ./database
COPY src ./src
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && cp target/release/laravel-rust-play /usr/local/bin/

FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --user-group --uid 10001 app
WORKDIR /app
COPY --from=server /usr/local/bin/laravel-rust-play /usr/local/bin/
COPY --from=assets /app/public ./public
COPY resources/views ./resources/views
RUN mkdir -p storage/app/public storage/app/private storage/logs && chown -R app:app storage
USER app

ENV APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000
EXPOSE 8000
HEALTHCHECK --interval=10s --timeout=3s --start-period=10s CMD curl -fsS "http://127.0.0.1:${SERVER_PORT}/up" || exit 1

ENTRYPOINT ["laravel-rust-play"]
