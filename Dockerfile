# Build the Rust server, then ship only the binary and the public assets.
FROM rust:1-slim-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY public ./public
RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app

# The binary resolves `public/` and `storage/` from the path it was built in
# (/app), so keep both in the same place in the runtime image.
COPY --from=build /app/target/release/lingo /usr/local/bin/lingo
COPY public ./public
RUN mkdir -p /app/storage

# Binding loopback (the local default) would be unreachable from outside the
# container, so the image listens on every interface. PORT is honoured too, for
# hosts such as Render that inject it.
ENV BIND_ADDR=0.0.0.0 \
    PORT=8000
EXPOSE 8000

CMD ["lingo"]
