# Build stage
FROM rust:1-trixie AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release --locked

# Runtime stage
FROM gcr.io/distroless/cc-debian13:nonroot

COPY --from=builder /app/target/release/market-maker /market-maker

EXPOSE 3001

ENTRYPOINT ["/market-maker"]