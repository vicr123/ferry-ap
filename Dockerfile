FROM ghcr.io/pnpm/pnpm:12-alpine AS pnpm
COPY frontend /app
WORKDIR /app
RUN apk add --no-cache libatomic

FROM pnpm AS node-deps
RUN --mount=type=cache,id=pnpm,target=/pnpm/store pnpm install --frozen-lockfile

FROM node-deps AS node-build
RUN pnpm runtime set node 26 -g
RUN pnpm run build

FROM rust:alpine AS rust-build
LABEL authors="victor"

WORKDIR /usr/src/ferry-ap
COPY . .
COPY --from=node-build /app/dist ./frontend/dist

WORKDIR /usr/src/ferry-ap
RUN cargo build --release

FROM alpine
COPY --from=rust-build /usr/src/ferry-ap/target/release/ferry-ap /usr/bin/ferry-ap

ENTRYPOINT ["/usr/bin/ferry-ap", "--configuration-file", "/etc/ferry/ferry.yaml"]