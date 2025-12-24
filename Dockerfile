FROM rust:alpine AS builder
WORKDIR /usr/src/cargito
COPY Cargo.toml ./
COPY src src
RUN cargo build --release

FROM alpine:latest
WORKDIR /usr/bin
COPY --from=builder /usr/src/cargito/target/release/cargito .
EXPOSE 8080
CMD ["cargito"]
