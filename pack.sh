#!/usr/bin/env bash
set -e

# 编译 release 版本
echo "Building release..."
cargo build --release

# 创建打包目录
VERSION=$(grep '^version' Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/')
PACK_DIR="oscivoid-${VERSION}"
rm -rf "$PACK_DIR"
mkdir -p "$PACK_DIR"

# 复制文件
cp target/release/oscivoid "$PACK_DIR/"
cp config.toml "$PACK_DIR/"
cp *.flf "$PACK_DIR/" 2>/dev/null || true
cp README.md "$PACK_DIR/" 2>/dev/null || true

# 创建压缩包
tar czf "${PACK_DIR}.tar.gz" "$PACK_DIR"

echo "Done! Package: ${PACK_DIR}.tar.gz"
ls -lh "${PACK_DIR}.tar.gz"
