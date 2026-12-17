FROM rust:1-bookworm AS build
WORKDIR /work
ENV CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/work/target CARGO_PROFILE_RELEASE_OPT_LEVEL=1 CARGO_PROFILE_RELEASE_DEBUG=0
COPY cde cde
COPY view view
RUN --mount=type=cache,id=kionov-linux-crates,target=/usr/local/cargo/registry --mount=type=cache,id=kionov-linux-build,target=/work/target touch cde/src/main.rs && cargo build --manifest-path cde/Cargo.toml --release --locked && touch view/src/main.rs && cargo build --manifest-path view/Cargo.toml --release --locked && cp target/release/kionov-cde target/release/kionov-view /usr/local/bin/
FROM node:24-bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl poppler-utils libx11-6 libgl1 libxkbcommon0 && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY cde/anmeldung/package*.json ./
RUN npm ci --omit=dev --ignore-scripts --no-audit --no-fund
COPY cde/anmeldung/gate.mjs ./
COPY view/assets assets
COPY view/web web
COPY --from=build /usr/local/bin/kionov-cde /usr/local/bin/kionov-view /usr/local/bin/
USER 10001:10001
