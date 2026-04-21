FROM rust:1.94-bookworm AS build

ARG APP_NAME=dioxus-confetti

RUN rustup target add wasm32-unknown-unknown

WORKDIR /app
COPY Cargo.toml Cargo.lock Dioxus.toml ./
COPY assets ./assets
COPY src ./src
COPY tailwind.css ./tailwind.css

# Match the CLI to the resolved crate version in Cargo.lock to avoid
# dx/dioxus asset-format mismatches during web builds.
RUN DIOXUS_VERSION="$(awk '/name = "dioxus"/ { getline; sub(/^version = "/, "", $0); sub(/"$/, "", $0); print $0; exit }' Cargo.lock)" \
    && cargo install dioxus-cli --version "${DIOXUS_VERSION}" --locked

RUN dx build --release --platform web --locked

FROM nginx:1.27-alpine AS runtime

ARG APP_NAME=dioxus-confetti

COPY --from=build /app/target/dx/${APP_NAME}/release/web/ /usr/share/nginx/html/

EXPOSE 80

CMD ["nginx", "-g", "daemon off;"]
