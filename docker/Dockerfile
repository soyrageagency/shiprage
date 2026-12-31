# shiprage, Claude Code and a browser in one container, to work on a server while you sleep.
# Build from the root of the repository: docker compose -f docker/compose.yml build
FROM rust:1-slim-trixie AS engine
WORKDIR /src
RUN apt-get update && apt-get install -y --no-install-recommends cmake g++ make perl && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY install.sh install.ps1 ./
COPY crates crates
# The program carries the plugin inside.
COPY .claude-plugin .claude-plugin
COPY agents agents
COPY hooks hooks
COPY skills skills
COPY studio studio
COPY templates templates
COPY ui ui
RUN cargo build --release --locked && strip target/release/shiprage

FROM node:24-trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
      ca-certificates chromium curl fonts-noto-core fonts-noto-color-emoji git python3 python3-fonttools ripgrep tini \
    && rm -rf /var/lib/apt/lists/* \
    && corepack enable pnpm

COPY --from=engine /src/target/release/shiprage /usr/local/bin/shiprage
COPY .claude-plugin /opt/shiprage/.claude-plugin
COPY agents /opt/shiprage/agents
COPY hooks /opt/shiprage/hooks
COPY skills /opt/shiprage/skills
COPY studio /opt/shiprage/studio
COPY templates /opt/shiprage/templates
COPY ui /opt/shiprage/ui

# Claude Code refuses to work unattended as root, and it should.
RUN mkdir -p /work /home/node/.claude && chown -R node:node /work /home/node
USER node
WORKDIR /tmp
RUN curl -fsSL https://claude.ai/install.sh | bash

ENV PATH=/home/node/.local/bin:$PATH \
    CLAUDE_CONFIG_DIR=/home/node/.claude \
    COREPACK_ENABLE_DOWNLOAD_PROMPT=0 \
    DISABLE_AUTOUPDATER=1 \
    SHIPRAGE_CONTAINER=1 \
    SHIPRAGE_PLUGIN=/opt/shiprage
WORKDIR /work
ENTRYPOINT ["tini", "--"]
CMD ["shiprage"]
