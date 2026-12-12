# syntax=docker/dockerfile:1
FROM rust:1-bookworm AS build
WORKDIR /src
ENV CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
# rust-toolchain.toml pins the toolchain; rustup installs it on first cargo call
COPY rust-toolchain.toml Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main(){}' > src/main.rs && touch src/lib.rs && cargo fetch --locked
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked --bin folio && cp target/release/folio /usr/local/bin/folio

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/* && useradd -u 10001 -m -d /app folio
WORKDIR /app
COPY --from=build /usr/local/bin/folio /usr/local/bin/folio
COPY --from=build /src/migrations /app/migrations
COPY --from=build /src/assets /app/assets
USER folio
ENV BIND_ADDR=0.0.0.0:8080 DATABASE_URL=sqlite:///data/blog.db MEDIA_DIR=/data/media RUST_LOG=folio=info,tower_http=info
EXPOSE 8080
HEALTHCHECK --interval=15s --timeout=5s --start-period=20s --retries=5 CMD curl -fsS http://127.0.0.1:8080/api/health || exit 1
CMD ["folio"]
