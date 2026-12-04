#!/usr/bin/env sh
# Build music-cli from source on macOS (Apple Silicon and Intel).
#
# Requirements: Xcode Command Line Tools (xcode-select --install) and a Rust
# toolchain (https://rustup.rs). No ALSA or ASIO libraries are needed: on macOS
# audio goes through CoreAudio via cpal.
#
# Usage:
#   ./scripts/build-macos.sh                  # build and install to ~/.local/bin/music
#   BIN_DIR=/usr/local/bin ./scripts/build-macos.sh
#   ./scripts/build-macos.sh --no-install     # build only, print the binary path
#   ./scripts/build-macos.sh --name music-cli
#   CARGO_TARGET=x86_64-apple-darwin ./scripts/build-macos.sh   # Intel slice on an ARM host

set -eu

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BIN_DIR="${BIN_DIR:-$HOME/.local/bin}"
INSTALL=1
NAME=music

die() { printf '%s\n' "$*" >&2; exit 1; }

while [ "$#" -gt 0 ]; do
    case "$1" in
        --no-install) INSTALL=0 ;;
        --name)
            [ "$#" -ge 2 ] || die "Usage: --name NAME"
            NAME=$2
            shift
            ;;
        -h|--help) sed -n '2,13p' "$0"; exit 0 ;;
        *) die "Unknown argument: $1" ;;
    esac
    shift
done
case "$NAME" in
    ''|[-_]*|*[!a-zA-Z0-9_-]*) die "Invalid command name: $NAME" ;;
esac
case "$BIN_DIR" in
    /*) ;;
    *) BIN_DIR="$PWD/$BIN_DIR" ;;
esac

if [ "$(uname -s)" != "Darwin" ]; then
    echo "This script builds on macOS only." >&2
    echo "Linux: install.sh · Windows: install.ps1" >&2
    exit 1
fi

HOST_ARCH="$(uname -m)"
case "$HOST_ARCH" in
    arm64) HOST_TARGET="aarch64-apple-darwin" ;;
    x86_64) HOST_TARGET="x86_64-apple-darwin" ;;
    *) echo "Unsupported architecture: $HOST_ARCH" >&2; exit 1 ;;
esac
TARGET="${CARGO_TARGET:-$HOST_TARGET}"
case "$TARGET" in
    aarch64-apple-darwin|x86_64-apple-darwin) ;;
    *) echo "Unsupported target: $TARGET (use aarch64-apple-darwin or x86_64-apple-darwin)" >&2; exit 1 ;;
esac

# cpal links against CoreAudio frameworks, so a compiler and linker must exist.
if ! xcode-select -p >/dev/null 2>&1; then
    echo "Xcode Command Line Tools are required (they provide cc and the macOS SDK):" >&2
    echo "  xcode-select --install" >&2
    exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
    for candidate in "$HOME/.cargo/bin/cargo" /opt/homebrew/bin/cargo /usr/local/bin/cargo; do
        if [ -x "$candidate" ]; then
            PATH="$(dirname "$candidate"):$PATH"
            export PATH
            break
        fi
    done
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "Rust toolchain not found (cargo is not in PATH). Install it with:" >&2
    echo "  curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal" >&2
    echo '  . "$HOME/.cargo/env"' >&2
    exit 1
fi

if ! CARGO_VERSION="$(cargo --version 2>&1)"; then
    echo "cargo is installed but not usable: $CARGO_VERSION" >&2
    echo "If you use rustup, pick a toolchain: rustup default stable" >&2
    exit 1
fi

cd "$ROOT"

if [ "$TARGET" != "$HOST_TARGET" ]; then
    if ! command -v rustup >/dev/null 2>&1; then
        echo "Cross-compiling to $TARGET needs rustup (cargo from Homebrew cannot add targets)." >&2
        echo "Install rustup: https://rustup.rs" >&2
        exit 1
    fi
    if ! rustup target list --installed 2>/dev/null | grep -qx "$TARGET"; then
        echo "Adding Rust target $TARGET ..." >&2
        rustup target add "$TARGET"
    fi
fi

echo "Building term-player ($TARGET) with $CARGO_VERSION ..." >&2
cargo build --release --locked --target "$TARGET"

BUILD_DIR="${CARGO_TARGET_DIR:-target}"
case "$BUILD_DIR" in
    /*) ;;
    *) BUILD_DIR="$ROOT/$BUILD_DIR" ;;
esac
BIN="$BUILD_DIR/$TARGET/release/term-player"
if [ ! -x "$BIN" ]; then
    echo "Build finished but $BIN is missing" >&2
    exit 1
fi

if [ "$INSTALL" -eq 1 ]; then
    hash_file() {
        if command -v shasum >/dev/null 2>&1; then
            shasum -a 256 < "$1"
        else
            sha256sum < "$1"
        fi | awk '{ print tolower($1) }'
    }

    dest="$BIN_DIR/$NAME"
    marker="$dest.music-cli.sha256"
    resolved=$(command -v "$NAME" || :)
    [ -z "$resolved" ] || [ "$resolved" = "$dest" ] ||
        die "Command $NAME is already taken. Choose a free name with --name."
    [ ! -L "$marker" ] || die "Installation metadata path is a link."
    [ ! -e "$marker" ] || [ -f "$marker" ] || die "Installation metadata path is occupied: $marker"
    old_digest=
    if [ -e "$dest" ] || [ -L "$dest" ]; then
        [ -f "$dest" ] && [ ! -L "$dest" ] && [ -f "$marker" ] ||
            die "Cannot verify ownership of $dest. Choose a free name with --name."
        old_digest=$(hash_file "$dest")
        [ "${#old_digest}" -eq 64 ] && grep -Fxq "$old_digest" "$marker" ||
            die "Cannot verify ownership of $dest. Choose a free name with --name."
    fi

    mkdir -p "$BIN_DIR"
    stage=$(mktemp -d "$BIN_DIR/.music-cli.XXXXXXXX")
    trap 'rm -f -- "$stage"/player "$stage"/owner; rmdir -- "$stage"' 0
    trap 'exit 1' HUP INT TERM
    install -m 755 "$BIN" "$stage/player"
    digest=$(hash_file "$stage/player")
    [ "${#digest}" -eq 64 ] || die "Could not compute the built binary SHA-256."
    printf '%s\n' "$digest" > "$stage/owner"
    if [ -n "$old_digest" ]; then printf '%s\n' "$old_digest" >> "$stage/owner"; fi
    mv -f -- "$stage/owner" "$marker"
    mv -f -- "$stage/player" "$dest"
    echo "Installed: $dest"
    case ":$PATH:" in
        *":$BIN_DIR:"*) echo "Run: $NAME" ;;
        *) echo "Add it to your PATH: export PATH=\"$BIN_DIR:\$PATH\"" ;;
    esac
else
    echo "Binary: $BIN"
fi
