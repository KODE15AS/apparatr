# --- Rust-bygg (dummy-main først for avhengighets-cache) ---
FROM rust:1-slim AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src
COPY src ./src
COPY web ./web
RUN touch src/main.rs && cargo build --release && cargo test --release

# --- Kjøretid ---
FROM debian:trixie-slim
RUN useradd -m -u 1000 app
COPY --from=build /app/target/release/apparatr /usr/local/bin/apparatr
ENV DB_STI=/data/apparatr.db WEB_PORT=8111 API_PORT=8112
USER app
EXPOSE 8111 8112
HEALTHCHECK --interval=30s --timeout=5s CMD ["apparatr", "helse"]
ENTRYPOINT ["/usr/local/bin/apparatr"]
