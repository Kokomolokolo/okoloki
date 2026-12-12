# Erster schritt das bauen
# lädt ein linux image, 
FROM rust:1-slim-bookworm AS builder
WORKDIR /build
COPY backend/ ./backend
WORKDIR /build/backend
RUN cargo build --release

# RUNTIME
FROM debain:bookworm-slim AS runtime
WORKDIR /app
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /build/backend/target/release/okoloki_backend /app/server
COPY frontend/ /app/frontend
EXPOSE 3000
CMD [ "/app/server" ]