#!/bin/sh
set -e

# Universal installer for agclip
# Usage: curl -fsSL https://raw.githubusercontent.com/wmasfoe/agclip/main/scripts/install.sh | bash

REPO="wmasfoe/agclip"
BINARY_NAME="agclip"
INSTALL_DIR="${HOME}/.local/bin"

if [ "$(id -u)" -eq 0 ]; then
    INSTALL_DIR="/usr/local/bin"
fi

mkdir -p "$INSTALL_DIR"

OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
ARCH="$(uname -m)"

case "$ARCH" in
    x86_64|amd64) ARCH="x86_64" ;;
    aarch64|arm64) ARCH="aarch64" ;;
    *) echo "Unsupported architecture: $ARCH" >&2; exit 1 ;;
esac

case "$OS" in
    darwin) TARGET="${ARCH}-apple-darwin" ;;
    linux) TARGET="${ARCH}-unknown-linux-gnu" ;;
    *) echo "Unsupported OS: $OS" >&2; exit 1 ;;
esac

echo "📦 Installing agclip for ${OS}-${ARCH}..."

# Check if building from source via cargo is available as fallback
if command -v cargo >/dev/null 2>&1; then
    echo "🔨 Building latest agclip via cargo..."
    cargo install --path "$(dirname "$0")/.." 2>/dev/null || cargo install agclip 2>/dev/null || true
fi

if [ ! -f "$INSTALL_DIR/$BINARY_NAME" ]; then
    echo "Downloading prebuilt binary from GitHub Releases..."
    RELEASE_URL="https://github.com/${REPO}/releases/latest/download/agclip-${TARGET}.tar.gz"
    TMP_DIR="$(mktemp -d)"
    trap 'rm -rf "$TMP_DIR"' EXIT
    if curl -fsSL "$RELEASE_URL" -o "$TMP_DIR/agclip.tar.gz" 2>/dev/null; then
        tar -xzf "$TMP_DIR/agclip.tar.gz" -C "$TMP_DIR"
        mv "$TMP_DIR/agclip" "$INSTALL_DIR/$BINARY_NAME"
        chmod +x "$INSTALL_DIR/$BINARY_NAME"
    fi
fi

if [ -f "$INSTALL_DIR/$BINARY_NAME" ]; then
    echo "✅ agclip installed successfully to $INSTALL_DIR/$BINARY_NAME"
    echo ""
    echo "Quick Start:"
    echo "  agclip setup <your-remote-host>"
else
    echo "⚠️ Binary could not be downloaded automatically."
    echo "You can build directly with: cargo install agclip"
fi
