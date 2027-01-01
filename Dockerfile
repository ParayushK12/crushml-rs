FROM rust:1-slim-bookworm AS builder

WORKDIR /app
COPY Cargo.toml ./
COPY src ./src

RUN cargo build --release --bin crushml

FROM debian:bookworm-slim

LABEL org.opencontainers.image.source="https://github.com/yashmehla/crushml-rs"
LABEL org.opencontainers.image.description="Fast Rust ML model quantizer, safetensors compressor, and edge/browser bundler."
LABEL org.opencontainers.image.licenses="MIT"

COPY --from=builder /app/target/release/crushml /usr/local/bin/crushml

WORKDIR /data
ENTRYPOINT ["crushml"]
CMD ["--help"]
