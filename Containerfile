# ---- Build stage ----
FROM docker.io/library/rust:1.95-slim AS builder

WORKDIR /app

# Cache dependency layer
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main(){}' > src/main.rs && cargo build --release && rm -rf src

COPY src/ src/
COPY static/ static/

# Touch main.rs so cargo sees it as changed
RUN touch src/main.rs && cargo build --release

# ---- Runtime stage ----
FROM docker.io/library/debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && \
    rm -rf /var/lib/apt/lists/*

RUN useradd -r -s /usr/sbin/nologin appuser

COPY --from=builder /app/target/release/sha256-checksum /usr/local/bin/sha256-checksum

USER appuser

ENV BIND_ADDR=0.0.0.0:8080
ENV MAX_UPLOAD_MB=512

EXPOSE 8080

ENTRYPOINT ["sha256-checksum"]
