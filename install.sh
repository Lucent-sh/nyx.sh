#!/bin/sh
set -eu

repo="your-org/nyx"
base_url="https://github.com/$repo/releases/latest/download"

os="$(uname -s)"
arch="$(uname -m)"

case "$os" in
  Linux)
    case "$arch" in
      x86_64|amd64) target="x86_64-unknown-linux-musl" ;;
      aarch64|arm64) target="aarch64-unknown-linux-musl" ;;
      *) echo "unsupported architecture: $arch" >&2; exit 1 ;;
    esac
    ext=""
    ;;
  Darwin)
    case "$arch" in
      x86_64|amd64) target="x86_64-apple-darwin" ;;
      aarch64|arm64) target="aarch64-apple-darwin" ;;
      *) echo "unsupported architecture: $arch" >&2; exit 1 ;;
    esac
    ext=""
    ;;
  MINGW*|MSYS*|CYGWIN*)
    target="x86_64-pc-windows-msvc"
    ext=".exe"
    ;;
  *)
    echo "unsupported OS: $os" >&2
    exit 1
    ;;
esac

version="$(curl -fsSL "https://api.github.com/repos/$repo/releases/latest" | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n 1)"
if [ -z "$version" ]; then
  echo "could not determine latest nyx version" >&2
  exit 1
fi

name="nyx-$version-$target$ext"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

curl -fsSL "$base_url/$name" -o "$tmp/nyx$ext"
curl -fsSL "$base_url/checksums.txt" -o "$tmp/checksums.txt"

expected="$(grep " $name$" "$tmp/checksums.txt" | awk '{print $1}')"
if [ -z "$expected" ]; then
  echo "checksum missing for $name" >&2
  exit 1
fi

if command -v sha256sum >/dev/null 2>&1; then
  actual="$(sha256sum "$tmp/nyx$ext" | awk '{print $1}')"
else
  actual="$(shasum -a 256 "$tmp/nyx$ext" | awk '{print $1}')"
fi

if [ "$actual" != "$expected" ]; then
  echo "checksum verification failed" >&2
  exit 1
fi

chmod +x "$tmp/nyx$ext"

if [ -w /usr/local/bin ]; then
  cp "$tmp/nyx$ext" /usr/local/bin/nyx
elif command -v sudo >/dev/null 2>&1; then
  sudo cp "$tmp/nyx$ext" /usr/local/bin/nyx
else
  mkdir -p "$HOME/.local/bin"
  cp "$tmp/nyx$ext" "$HOME/.local/bin/nyx"
fi

echo "nyx installed. Run 'nyx' to start."
