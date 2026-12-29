#!/usr/bin/env bash
# Build Rust -> WebAssembly ke folder dist/. Dipakai oleh Vercel dan lokal.
set -euo pipefail
cd "$(dirname "$0")"

export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
export PATH="$CARGO_HOME/bin:$PATH"
export RUSTUP_INIT_SKIP_PATH_CHECK=yes

# Build script cargo tidak bisa jalan di filesystem noexec (mis. mount NTFS).
if [ -z "${CARGO_TARGET_DIR:-}" ] &&
  findmnt -no OPTIONS -T . 2>/dev/null | grep -q noexec; then
  export CARGO_TARGET_DIR="${TMPDIR:-/tmp}/tahun-baru-target"
fi
TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"

# Proc-macro butuh linker C (belum tentu ada di image build).
if ! command -v cc >/dev/null 2>&1 && command -v dnf >/dev/null 2>&1; then
  dnf install -y gcc
fi

if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs |
    sh -s -- -y --profile minimal --default-toolchain stable
fi
rustup show active-toolchain >/dev/null 2>&1 || rustup default stable
rustup target add wasm32-unknown-unknown

[ -f Cargo.lock ] || cargo generate-lockfile
cargo build --release --target wasm32-unknown-unknown

# Versi CLI wasm-bindgen harus sama persis dengan versi library di Cargo.lock.
VERSION="$(grep -A1 '^name = "wasm-bindgen"$' Cargo.lock | sed -n 's/^version = "\(.*\)"/\1/p')"
BINDGEN="$(command -v wasm-bindgen || true)"
if [ -z "$BINDGEN" ] || [ "$("$BINDGEN" --version | awk '{print $2}')" != "$VERSION" ]; then
  if [ "$(uname -s)-$(uname -m)" = "Linux-x86_64" ]; then
    NAME="wasm-bindgen-$VERSION-x86_64-unknown-linux-musl"
    TMP_TOOLS="$(mktemp -d)"
    curl -sSfL "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$VERSION/$NAME.tar.gz" |
      tar -xz -C "$TMP_TOOLS"
    mkdir -p "$CARGO_HOME/bin"
    mv "$TMP_TOOLS/$NAME/wasm-bindgen" "$CARGO_HOME/bin/wasm-bindgen"
    rm -rf "$TMP_TOOLS"
    BINDGEN="$CARGO_HOME/bin/wasm-bindgen"
  else
    cargo install wasm-bindgen-cli --version "$VERSION" --locked
    BINDGEN="$CARGO_HOME/bin/wasm-bindgen"
  fi
fi

rm -rf dist
mkdir -p dist
cp -r web/. dist/
"$BINDGEN" --target web --no-typescript --out-dir dist/pkg \
  "$TARGET_DIR/wasm32-unknown-unknown/release/tahun_baru.wasm"
echo "Selesai: hasil build ada di dist/"
