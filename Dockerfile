FROM rust:1.93 AS builder

WORKDIR /usr/src/matrix-bridge-teams

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy manifests
COPY Cargo.toml Cargo.lock* ./

# Create dummy main.rs to build dependencies
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

# Copy actual source
COPY src ./src

# Build for release
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Copy binary from builder
COPY --from=builder /usr/src/matrix-bridge-teams/target/release/matrix-bridge-teams /usr/local/bin/matrix-bridge-teams

# Create data directory
RUN mkdir -p /data

# Expose default port
EXPOSE 9006

# Health check
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:9006/health || exit 1

# Set default config path
ENV CONFIG_PATH=/data/config.yaml

# Run the bridge
ENTRYPOINT ["matrix-bridge-teams"]
