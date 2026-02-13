# Builder Stage
FROM rustlang/rust:nightly as builder

WORKDIR /usr/src/app
COPY . .

# Build release binary
RUN cargo build --release

# Runtime Stage
FROM debian:testing-slim

# Install system dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /usr/local/bin

# Copy binary from builder
COPY --from=builder /usr/src/app/target/release/flash-oracle .

# Copy config files if needed (e.g., if you have channels.json or .env locally, 
# although .env is usually passed via docker-compose)
# COPY channels.json . 

# Explicitly expose metrics port
EXPOSE 3000

CMD ["./flash-oracle"]
