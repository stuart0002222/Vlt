# syntax=docker/dockerfile:1

# ---- Build stage: compile the release binary ----
FROM rust:1-slim-trixie AS build
WORKDIR /src

# Build dependencies first so code changes don't rebuild them.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs \
 && cargo build --release --locked \
 && rm -rf src

COPY migrations ./migrations
COPY templates ./templates
COPY static ./static
COPY src ./src
RUN touch src/main.rs && cargo build --release --locked

# ---- Runtime stage: just the binary (no shell, no package manager) ----
FROM gcr.io/distroless/cc-debian13
COPY --from=build /src/target/release/vlt /usr/local/bin/vlt

ENV VLT_BIND=0.0.0.0:8020 \
    VLT_DATA_DIR=/data \
    VLT_STATE_DIR=/state

USER 1000:1000
EXPOSE 8020
VOLUME ["/data", "/state"]
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD ["/usr/local/bin/vlt", "healthcheck"]
ENTRYPOINT ["/usr/local/bin/vlt"]
