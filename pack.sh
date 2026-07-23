#!/usr/bin/env bash
set -e

# Usage: TARGET=x86_64-unknown-linux-musl ./pack.sh
# 默认用 musl 编译，产出自包含的静态二进制
TARGET="${TARGET:-x86_64-unknown-linux-musl}"

echo "Building release (target: $TARGET)..."
cargo build --release --target "$TARGET"

VERSION=$(grep '^version' Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/')
PACK_DIR="oscivoid-${VERSION}"
rm -rf "$PACK_DIR"
mkdir -p "$PACK_DIR"

cp "target/$TARGET/release/oscivoid" "$PACK_DIR/"
cp config.toml "$PACK_DIR/" 2>/dev/null || true
cp README.md "$PACK_DIR/" 2>/dev/null || true

tar czf "${PACK_DIR}.tar.gz" "$PACK_DIR"
rm -r "$PACK_DIR"

echo "Done! ${PACK_DIR}.tar.gz"
ls -lh "${PACK_DIR}.tar.gz"
