#!/bin/sh
# Installs shiprage and connects it to Claude Code and Codex, from this repository's GitHub releases.
#   curl -fsSL https://raw.githubusercontent.com/soyrageagency/shiprage/main/install.sh | sh
# Options (environment): SHIPRAGE_VERSION=v0.1.0  SHIPRAGE_DIR=$HOME/.local/bin
set -eu

repo="soyrageagency/shiprage"
version="${SHIPRAGE_VERSION:-latest}"
dir="${SHIPRAGE_DIR:-$HOME/.local/bin}"

case "$(uname -s)" in
  Linux) os="unknown-linux-musl" ;;
  Darwin) os="apple-darwin" ;;
  *) echo "Unsupported system: $(uname -s). Use install.ps1 on Windows or 'cargo install --git https://github.com/soyrageagency/shiprage shiprage'." >&2; exit 1 ;;
esac
case "$(uname -m)" in
  x86_64 | amd64) arch="x86_64" ;;
  arm64 | aarch64) arch="aarch64" ;;
  *) echo "Unsupported CPU: $(uname -m). Try 'cargo install --git https://github.com/soyrageagency/shiprage shiprage'." >&2; exit 1 ;;
esac

asset="shiprage-${arch}-${os}.tar.gz"
if [ "$version" = "latest" ]; then
  base="https://github.com/${repo}/releases/latest/download"
else
  base="https://github.com/${repo}/releases/download/${version}"
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

echo "Downloading ${asset}…"
curl -fsSL "${base}/${asset}" -o "${tmp}/${asset}"
curl -fsSL "${base}/${asset}.sha256" -o "${tmp}/${asset}.sha256"

expected="$(cut -d ' ' -f 1 < "${tmp}/${asset}.sha256")"
if command -v sha256sum >/dev/null 2>&1; then
  actual="$(sha256sum "${tmp}/${asset}" | cut -d ' ' -f 1)"
else
  actual="$(shasum -a 256 "${tmp}/${asset}" | cut -d ' ' -f 1)"
fi
if [ "$expected" != "$actual" ]; then
  echo "Checksum mismatch for ${asset}. Aborting." >&2
  exit 1
fi

tar -xzf "${tmp}/${asset}" -C "$tmp"
mkdir -p "$dir"
install -m 0755 "${tmp}/shiprage" "${dir}/shiprage"

# Versions before 0.2.0 have no setup.
if "${dir}/shiprage" setup --help >/dev/null 2>&1; then
  SHIPRAGE_DIR="$dir" "${dir}/shiprage" setup --yes || true
  exit 0
fi
echo "Installed $("${dir}/shiprage" --version) to ${dir}/shiprage"
case ":$PATH:" in
  *":$dir:"*) ;;
  *) echo "Add ${dir} to your PATH, for example: echo 'export PATH=\"${dir}:\$PATH\"' >> ~/.profile" ;;
esac
