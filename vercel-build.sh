#!/bin/bash
# Lệnh dựng app trên máy chủ Vercel: cài Rust + công cụ Dioxus, rồi dựng bản chính thức vào dist/public.
# Chỉ cần 2 biến công khai SUPABASE_URL và SUPABASE_PUBLISHABLE_KEY (khai báo trong Vercel → Settings → Environment Variables).
set -euo pipefail

if [ -z "${SUPABASE_URL:-}" ] || [ -z "${SUPABASE_PUBLISHABLE_KEY:-}" ]; then
  echo "Thiếu SUPABASE_URL hoặc SUPABASE_PUBLISHABLE_KEY trong Environment Variables của Vercel" >&2
  exit 1
fi

export PATH="$HOME/.cargo/bin:$PATH"

# Trình biên dịch C cho các thư viện Rust cần bước dựng phụ
if ! command -v cc >/dev/null 2>&1; then
  dnf install -y gcc >/dev/null
fi

if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
fi
rustup target add wasm32-unknown-unknown

DX_VERSION=0.7.10
if ! dx --version 2>/dev/null | grep -q "$DX_VERSION"; then
  curl -sSfL "https://github.com/DioxusLabs/dioxus/releases/download/v${DX_VERSION}/dx-x86_64-unknown-linux-gnu.tar.gz" \
    | tar xz -C "$HOME/.cargo/bin" dx
fi

rm -rf dist
dx bundle --platform web --release --out-dir dist
