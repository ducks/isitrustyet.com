FROM rust:1.94.1-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY templates ./templates
RUN cargo build --locked --release
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /src/target/release/observatory /src/target/release/maintain /usr/local/bin/
COPY config.toml ./
COPY data/migrations ./data/migrations
COPY static ./static
USER 65532:65532
ENV OBSERVATORY_BIND=0.0.0.0:3080
EXPOSE 3080
HEALTHCHECK --interval=30s --timeout=3s CMD curl -fsS http://127.0.0.1:3080/healthz || exit 1
CMD ["observatory"]
