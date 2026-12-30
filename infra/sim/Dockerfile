FROM rust:1.85-slim-bookworm AS rust-builder
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY libs/mine-terrain/Cargo.toml libs/mine-terrain/Cargo.toml
COPY libs/mine-terrain/src libs/mine-terrain/src
COPY libs/mine-terrain/fixtures libs/mine-terrain/fixtures
COPY services/sim/Cargo.toml services/sim/Cargo.toml
COPY services/sim/src services/sim/src
RUN cargo build --release --package mine_terrain --package sim
RUN /build/target/release/mine-terrain build /build/libs/mine-terrain/fixtures/open_pit.mine.xml --out /build/open_pit.mine-map.json

FROM node:22-slim AS ios
WORKDIR /build/apps/ios
COPY libs/guardrails/package.json /build/libs/guardrails/package.json
COPY apps/ios/package.json apps/ios/package-lock.json ./
RUN npm ci --no-audit --no-fund
COPY apps/ios/angular.json apps/ios/tsconfig.json apps/ios/tsconfig.app.json ./
COPY apps/ios/src ./src
COPY apps/ios/public ./public
RUN npm run build

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends curl ca-certificates && rm -rf /var/lib/apt/lists/*
RUN useradd --system --create-home appuser
WORKDIR /app
COPY --from=rust-builder /build/target/release/sim ./bin/sim
COPY --from=ios /build/apps/ios/dist/ios/browser ./ios
COPY --from=rust-builder /build/open_pit.mine-map.json ./data/open_pit.mine-map.json
USER appuser
EXPOSE 8080
CMD ["sh", "-c", "exec ./bin/sim demo --graph data/open_pit.mine-map.json --static ios --host 0.0.0.0 --port 8080 --seed ${SIM_SEED:-42}"]
