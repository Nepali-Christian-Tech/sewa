# Sewa App: the server and the built web app in one image.
#
#   docker run -d -p 8787:8787 \
#     -v sewa-data:/data -v sewa-songs:/srv/webpresent/songs \
#     ghcr.io/nepali-christian-tech/sewa:latest
#
# Put HTTPS in front (Caddy, see server/deploy/Caddyfile): session cookies are
# Secure by default. Settings are WEBPRESENT_* environment variables
# (server/src/config.rs). First admin and library import, once:
#   docker exec -it <container> webpresent create-admin <email>
#   docker exec <container> webpresent import-library /srv/webpresent/songs/all.json

# ---- Build: the WASM, the web app, and the server binary ----
FROM rust:1-bookworm AS build

# Node 22 for the web app, copied from the official image (node, npm, npx).
COPY --from=node:22-bookworm /usr/local/bin/node /usr/local/bin/node
COPY --from=node:22-bookworm /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s /usr/local/lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
 && ln -s /usr/local/lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx

# wasm-pack builds crates/lyrics-wasm and crates/formats-wasm for the browser.
RUN rustup target add wasm32-unknown-unknown \
 && cargo install --locked wasm-pack --version 0.15.1

WORKDIR /src

# npm packages first, so this layer is reused while package files are unchanged.
COPY app/package.json app/package-lock.json app/
RUN cd app && npm ci

COPY . .
# `npm run build` runs `npm run wasm` first (prebuild).
RUN cd app && npm run build
RUN cargo build --release --locked -p server

# ---- Run: a small Debian with only the binary and the static files ----
FROM debian:bookworm-slim

RUN useradd --system --home /data --shell /usr/sbin/nologin webpresent \
 && mkdir -p /data /srv/webpresent

COPY --from=build /src/target/release/server /usr/local/bin/webpresent
COPY --from=build /src/app/dist/ /srv/webpresent/
RUN chown -R webpresent:webpresent /data /srv/webpresent/songs

ENV WEBPRESENT_ADDR=0.0.0.0:8787 \
    WEBPRESENT_DB=/data/webpresent.db \
    WEBPRESENT_STATIC=/srv/webpresent \
    RUST_LOG=info

# /data: the database and its daily backups.
# /srv/webpresent/songs: publishing rewrites the library files here.
VOLUME ["/data", "/srv/webpresent/songs"]
USER webpresent
WORKDIR /data
EXPOSE 8787
CMD ["webpresent"]
