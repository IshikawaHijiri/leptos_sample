FROM rust:1-bookworm

RUN apt-get update && apt-get install -y \
    curl ca-certificates pkg-config \
  && rm -rf /var/lib/apt/lists/*

# webアセンブリにビルドするためのターゲット
RUN rustup target add wasm32-unknown-unknown
RUN cargo install --locked trunk
RUN cargo install cargo-generate

WORKDIR /app
