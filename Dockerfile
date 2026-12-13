FROM rust:1.88-bookworm AS builder AS builder
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/aetherial-storage /usr/local/bin/aetherial-storage
EXPOSE 9000
VOLUME ["/data"]
ENV AETHERIAL_S3_BIND=0.0.0.0:9000
ENV AETHERIAL_S3_DATA_DIR=/data
CMD ["aetherial-storage"]

