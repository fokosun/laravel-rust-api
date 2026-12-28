FROM rust:1-slim-trixie

ARG LARAVEL_INSTALL_URL

# 1. Copy Node.js 22 LTS & modern npm directly from official Node image
COPY --from=node:22-slim /usr/local/bin /usr/local/bin
COPY --from=node:22-slim /usr/local/lib/node_modules /usr/local/lib/node_modules

# 2. Install C compiler, Git, OpenSSL, and SQLite development headers
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    git \
    build-essential \
    pkg-config \
    libssl-dev \
    libsqlite3-dev \
    sqlite3 \
    && rm -rf /var/lib/apt/lists/*

# 3. Install Unified Laravel CLI
RUN set -e && curl -fsSL "${LARAVEL_INSTALL_URL}" | sh
ENV PATH="/root/.laravel/bin:${PATH}"

# 4. Fail the build immediately if any required tool is missing or outdated
RUN rustc --version \
    && cargo --version \
    && node --version \
    && npm --version \
    && git --version \
    && sqlite3 --version \
    && laravel --version

WORKDIR /app
