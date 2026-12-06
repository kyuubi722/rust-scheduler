FROM rust:1-alpine AS build
RUN apk add --no-cache musl-dev
WORKDIR /app
COPY . .
RUN cargo build --release --bin scheduler

# Static binary with bundled TLS roots, so nothing else is needed at runtime.
FROM scratch
COPY --from=build /app/target/release/scheduler /scheduler
ENTRYPOINT ["/scheduler"]
