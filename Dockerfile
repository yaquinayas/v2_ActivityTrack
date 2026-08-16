FROM rust:1.88-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install --yes --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 10001 appuser

WORKDIR /app

COPY --from=builder /app/target/release/v2ActivityTrackingService /usr/local/bin/activity-tracking-service
COPY keys/public.pem ./keys/public.pem

ENV SERVER_ADDRESS=0.0.0.0:3000

EXPOSE 3000

USER appuser

ENTRYPOINT ["activity-tracking-service"]
