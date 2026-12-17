FROM rust:1-bookworm AS build
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY assets assets
COPY beispiele beispiele
COPY src src
COPY Werkzeuge/KIONOV-Sync.ps1 Werkzeuge/
RUN cargo build --release --locked --jobs 1

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl libx11-6 libgl1 libxkbcommon0 && rm -rf /var/lib/apt/lists/* && useradd --system --uid 10001 --create-home cde && install -d -o cde -g cde /data
COPY --from=build /build/target/release/kionov-cde /usr/local/bin/kionov-cde
ENV CDE_HOSTED=1 CDE_GATE_FILE=/run/secrets/gate
USER cde
ENTRYPOINT ["kionov-cde","--serve","/data/projekte.sqlite"]
