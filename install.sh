#!/usr/bin/env sh
set -eu

REPO="aetherial-online/aetherial-storage"
INSTALL_DIR="${INSTALL_DIR:-/usr/local/bin}"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Linux)
    case "$ARCH" in
      x86_64|amd64) TARGET="x86_64-unknown-linux-gnu" ;;
      aarch64|arm64) TARGET="aarch64-unknown-linux-gnu" ;;
      *) echo "Unsupported Linux architecture: $ARCH"; exit 1 ;;
    esac
    ;;
  Darwin)
    case "$ARCH" in
      x86_64) TARGET="x86_64-apple-darwin" ;;
      arm64) TARGET="aarch64-apple-darwin" ;;
      *) echo "Unsupported macOS architecture: $ARCH"; exit 1 ;;
    esac
    ;;
  *)
    echo "Unsupported OS: $OS"; exit 1 ;;
esac

TAG="$(curl -fsSL "https://github.com{REPO}/releases/latest" | grep '"tag_name":' | sed -E 's/.*"([^"]+)".*/\1/')"
URL="https://github.com{REPO}/releases/download/${TAG}/aetherial-storage-${TAG}-${TARGET}"

echo "Downloading Ætherial Storage ${TAG} (${TARGET})..."
TMP_BIN="$(mktemp)"
curl -fsSL "$URL" -o "$TMP_BIN"
chmod +x "$TMP_BIN"

if [ -w "$INSTALL_DIR" ]; then
  mv "$TMP_BIN" "${INSTALL_DIR}/aetherial-storage"
else
  sudo mv "$TMP_BIN" "${INSTALL_DIR}/aetherial-storage"
fi

echo "Installed aetherial-storage ${TAG} to ${INSTALL_DIR}/aetherial-storage"
echo "Run 'aetherial-storage cli' to get started!"
