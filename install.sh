#!/usr/bin/env bash
set -euo pipefail

REPO="kyoko-df/fsa-kit"

usage() {
  cat <<'EOF'
Usage:
  ./install.sh [--version vX.Y.Z] [--dir DIR]

Examples:
  ./install.sh
  ./install.sh --version v0.2.0
  ./install.sh --dir ~/.local/bin
EOF
}

VERSION=""
INSTALL_DIR=""

while [ $# -gt 0 ]; do
  case "$1" in
    --version)
      VERSION="${2:-}"
      shift 2
      ;;
    --dir)
      INSTALL_DIR="${2:-}"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Unknown argument: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || { echo "Missing required command: $1" >&2; exit 1; }
}

need_cmd uname
need_cmd curl
need_cmd tar

OS="$(uname -s)"
ARCH="$(uname -m)"

case "${OS}" in
  Darwin) PLATFORM="macos" ;;
  Linux) PLATFORM="linux" ;;
  *)
    echo "Unsupported OS: ${OS}" >&2
    exit 1
    ;;
esac

case "${ARCH}" in
  x86_64) ARCH="x86_64" ;;
  arm64) ARCH="arm64" ;;
  aarch64) ARCH="arm64" ;;
  *)
    echo "Unsupported arch: ${ARCH}" >&2
    exit 1
    ;;
esac

if [ -z "${VERSION}" ]; then
  VERSION="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" | tr -d '\r' | grep -E '"tag_name"\s*:\s*"' | head -n 1 | sed -E 's/.*"tag_name"\s*:\s*"([^"]+)".*/\1/')"
fi

if [ -z "${VERSION}" ]; then
  echo "Failed to resolve release version" >&2
  exit 1
fi

VERSION_NO_V="${VERSION#v}"
ASSET="fsa-kit-${VERSION_NO_V}-${PLATFORM}-${ARCH}.tar.gz"
URL="https://github.com/${REPO}/releases/download/${VERSION}/${ASSET}"

TMP_DIR="$(mktemp -d)"
cleanup() { rm -rf "${TMP_DIR}"; }
trap cleanup EXIT

echo "Downloading ${URL}"
curl -fL --retry 3 --retry-delay 1 -o "${TMP_DIR}/${ASSET}" "${URL}"

tar -C "${TMP_DIR}" -xzf "${TMP_DIR}/${ASSET}"

if [ ! -f "${TMP_DIR}/fsa" ]; then
  echo "Downloaded archive does not contain expected 'fsa' binary" >&2
  exit 1
fi

if [ -z "${INSTALL_DIR}" ]; then
  if [ "$(id -u)" -eq 0 ]; then
    INSTALL_DIR="/usr/local/bin"
  else
    INSTALL_DIR="${HOME}/.local/bin"
  fi
fi

mkdir -p "${INSTALL_DIR}"

DEST="${INSTALL_DIR}/fsa"

if [ -w "${INSTALL_DIR}" ]; then
  install -m 0755 "${TMP_DIR}/fsa" "${DEST}"
else
  need_cmd sudo
  sudo install -m 0755 "${TMP_DIR}/fsa" "${DEST}"
fi

echo "Installed: ${DEST}"
echo "Verify: fsa --help"

case ":${PATH}:" in
  *":${INSTALL_DIR}:"*) ;;
  *)
    echo "Note: '${INSTALL_DIR}' is not in PATH."
    echo "Add to shell profile:"
    echo "  export PATH=\"${INSTALL_DIR}:\$PATH\""
    ;;
esac
