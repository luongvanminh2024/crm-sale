#!/bin/bash
# Lệnh dựng app trên máy chủ Vercel: cài Rust + công cụ Dioxus, rồi dựng bản chính thức vào dist/public.
# Chỉ cần 2 biến công khai SUPABASE_URL và SUPABASE_PUBLISHABLE_KEY (khai báo trong Vercel → Settings → Environment Variables).
set -euo pipefail

if [ -z "${SUPABASE_URL:-}" ] || [ -z "${SUPABASE_PUBLISHABLE_KEY:-}" ]; then
  echo "Thiếu SUPABASE_URL hoặc SUPABASE_PUBLISHABLE_KEY trong Environment Variables của Vercel" >&2
  exit 1
fi

TOOLS_DIR="$PWD/.tools/bin"
mkdir -p "$TOOLS_DIR"
export PATH="$TOOLS_DIR:$HOME/.cargo/bin:$PATH"

# Trình biên dịch C cho các thư viện Rust cần bước dựng phụ
if ! command -v cc >/dev/null 2>&1; then
  dnf install -y gcc >/dev/null
fi

if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
fi
# Dùng bản Rust mới nhất (bản cài sẵn trên Vercel có thể cũ)
rustup toolchain install stable --profile minimal --target wasm32-unknown-unknown
rustup default stable
cargo --version

DX_VERSION=0.7.10
if ! dx --version 2>/dev/null | grep -q "$DX_VERSION"; then
  curl -sSfL "https://github.com/DioxusLabs/dioxus/releases/download/v${DX_VERSION}/dx-x86_64-unknown-linux-gnu.tar.gz" \
    | tar xz -C "$TOOLS_DIR" dx
fi

rm -rf dist
dx bundle --platform web --release --out-dir dist
