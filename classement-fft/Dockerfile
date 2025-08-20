# Use Rust 1.75 as base image
FROM rust:1.75-slim as builder

# Set working directory
WORKDIR /usr/src/app

# Copy the entire project
COPY . .

# Build the application in release mode
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Create app user
RUN useradd -r -s /bin/false app

# Set working directory
WORKDIR /app

# Copy the binary from builder stage
COPY --from=builder /usr/src/app/target/release/classement-fft /app/

# Change ownership to app user
RUN chown app:app /app/classement-fft

# Switch to app user
USER app

# Run the application
CMD ["./classement-fft"]
