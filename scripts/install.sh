#!/usr/bin/env bash
set -euo pipefail

REPO="HamidRezaAshkiyan/ashkan-hub"
INSTALL_CLI=true
INSTALL_APP=true

for arg in "$@"; do
  case "$arg" in
    --cli-only) INSTALL_APP=false ;;
    --app-only) INSTALL_CLI=false ;;
    -h|--help)
      echo "Usage: install.sh [--cli-only | --app-only]"
      exit 0
      ;;
  esac
done

OS="$(uname -s)"
ARCH="$(uname -m)"

echo "==> Fetching latest release metadata for ${REPO}..."
RELEASE_JSON="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest")"
TAG="$(printf '%s' "$RELEASE_JSON" | python3 -c 'import json,sys; print(json.load(sys.stdin)["tag_name"])')"
echo "==> Latest version: ${TAG}"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

find_asset_url() {
  local pattern="$1"
  printf '%s' "$RELEASE_JSON" | python3 -c "
import json, re, sys
assets = json.load(sys.stdin).get('assets', [])
pat = re.compile(sys.argv[1], re.I)
for a in assets:
    if pat.search(a['name']):
        print(a['browser_download_url'])
        sys.exit(0)
" "$pattern"
}

if [ "$INSTALL_CLI" = true ]; then
  if [ "$OS" = "Darwin" ]; then
    CLI_URL="$(find_asset_url 'ashkan-hub-cli.*macos.*arm64.*\.tar\.gz$')"
  else
    CLI_URL="$(find_asset_url 'ashkan-hub-cli.*linux.*x86_64.*\.tar\.gz$')"
  fi

  if [ -n "$CLI_URL" ]; then
    echo "==> Downloading Ashkan Hub CLI..."
    curl -fL "$CLI_URL" -o "${TMP_DIR}/cli.tar.gz"
    tar -xzf "${TMP_DIR}/cli.tar.gz" -C "${TMP_DIR}"
    mkdir -p "${HOME}/.local/bin"
    cp "${TMP_DIR}/ashkan-hub" "${HOME}/.local/bin/ashkan-hub"
    chmod +x "${HOME}/.local/bin/ashkan-hub"
    echo "✓ Installed CLI to ${HOME}/.local/bin/ashkan-hub"
    if ! command -v ashkan-hub >/dev/null 2>&1; then
      echo "  Add to PATH: export PATH=\"\$HOME/.local/bin:\$PATH\""
    fi
  else
    echo "! No CLI tarball found for ${OS}/${ARCH} in ${TAG}."
  fi
fi

if [ "$INSTALL_APP" = true ] && [ "$OS" = "Darwin" ]; then
  DMG_URL="$(find_asset_url 'Ashkan.Hub.*aarch64\.dmg$')"
  if [ -n "$DMG_URL" ]; then
    echo "==> Downloading Ashkan Hub Desktop (.dmg)..."
    curl -fL "$DMG_URL" -o "${TMP_DIR}/AshkanHub.dmg"
    MOUNT_POINT="${TMP_DIR}/mnt"
    mkdir -p "$MOUNT_POINT"
    hdiutil attach -nobrowse -quiet -mountpoint "$MOUNT_POINT" "${TMP_DIR}/AshkanHub.dmg"
    APP_SRC="$(find "$MOUNT_POINT" -maxdepth 1 -name '*.app' | head -n 1)"
    if [ -n "$APP_SRC" ]; then
      TARGET_DIR="/Applications"
      if [ ! -w "$TARGET_DIR" ]; then
        TARGET_DIR="${HOME}/Applications"
        mkdir -p "$TARGET_DIR"
      fi
      APP_NAME="$(basename "$APP_SRC")"
      rm -rf "${TARGET_DIR}/${APP_NAME}"
      ditto "$APP_SRC" "${TARGET_DIR}/${APP_NAME}"
      xattr -dr com.apple.quarantine "${TARGET_DIR}/${APP_NAME}" 2>/dev/null || true
      echo "✓ Installed Desktop App to ${TARGET_DIR}/${APP_NAME}"
    fi
    hdiutil detach -quiet "$MOUNT_POINT" || true
  else
    echo "! No macOS .dmg asset found in ${TAG}."
  fi
fi

echo "==> Done! Run 'ashkan-hub list' or open Ashkan Hub."
