#!/usr/bin/env sh
# music-cli installer for Linux
# Usage: curl -fsSL https://raw.githubusercontent.com/noobsera13-hash/music-cli/main/install.sh | sh -s -- [--name NAME]

set -eu

repo=noobsera13-hash/music-cli
bin_dir="$HOME/.local/bin"
name=music
explicit_name=false
uninstall=false
purge=false

die() { printf '%s\n' "$*" >&2; exit 1; }

while [ "$#" -gt 0 ]; do
    case "$1" in
        --name)
            [ "$#" -ge 2 ] || die "Usage: --name NAME"
            name=$2
            explicit_name=true
            shift
            ;;
        --uninstall) uninstall=true ;;
        --purge-data) purge=true ;;
        *) die "Unknown option: $1" ;;
    esac
    shift
done
case "$name" in
    ''|[-_]*|*[!a-zA-Z0-9_-]*) die "Invalid command name: $name" ;;
esac
if "$purge" && ! "$uninstall"; then die "--purge-data requires --uninstall."; fi

hash_file() {
    sha256sum < "$1" | awk '{ print tolower($1) }'
}

owned() {
    [ -f "$1" ] && [ ! -L "$1" ] || return 1
    digest=$(hash_file "$1")
    [ -n "$digest" ] || return 1
    # Pre-marker release assets, including installations made by the old script.
    case "$digest" in
        57c9eb06373f36bf01082a86923f261f2f24c53922624c3979bb284de65e30eb|\
        fa9d961821bd36e2dc79921c2a734cf1560ff9bfa5c490b53ea6c7c44831e1c2|\
        3b0a268dff97ce2770097dc970be7e615e0f298112f9cf0f7eaf4e1df1097c53|\
        e56bc802853793d6b330e134a1dd8f1a77b5c43554474dba687ad77699e45a8f) return 0 ;;
    esac
    [ -f "$1.music-cli.sha256" ] && [ ! -L "$1.music-cli.sha256" ] &&
        grep -Fxq "$digest" "$1.music-cli.sha256"
}

conflict() {
    target="$bin_dir/$1"
    if { [ -e "$target" ] || [ -L "$target" ]; } && ! owned "$target"; then
        return 0
    fi
    resolved=$(command -v "$1" || :)
    [ -n "$resolved" ] && [ "$resolved" != "$target" ]
}

purge_data() {
    case "${XDG_CONFIG_HOME:-}" in
        /*) data_dir="$XDG_CONFIG_HOME/term-player" ;;
        *) data_dir="$HOME/.config/term-player" ;;
    esac
    [ ! -L "$data_dir" ] || die "Data directory is a link: $data_dir"
    for managed_dir in lyrics_cache bin; do
        [ ! -L "$data_dir/$managed_dir" ] ||
            die "Managed directory is a link: $data_dir/$managed_dir"
    done
    rm -f -- "$data_dir/config.json" "$data_dir/config.lock" "$data_dir/library_cache.json" \
        "$data_dir/ytm-session" "$data_dir/bin/yt-dlp"
    for lyric in "$data_dir"/lyrics_cache/*.json; do
        id=${lyric##*/}
        id=${id%.json}
        case "$id" in ''|*[!0-9a-fA-F]*) continue ;; esac
        [ "${#id}" -ne 16 ] || rm -f -- "$lyric"
    done
    rmdir -- "$data_dir/lyrics_cache" "$data_dir/bin" "$data_dir" 2>/dev/null || :
    printf 'Purged settings, caches, session and helper. Library and downloads remain in place.\n'
}

command -v sha256sum >/dev/null 2>&1 || die "sha256sum is required."
if "$uninstall"; then
    target="$bin_dir/$name"
    if [ -e "$target" ] || [ -L "$target" ]; then
        owned "$target" || die "Cannot verify ownership of $target. Choose the installed name with --name."
        rm -f -- "$target" "$target.music-cli.sha256"
        printf 'Removed %s\n' "$target"
    else
        printf 'No installation at %s\n' "$target"
    fi
    if "$purge"; then purge_data; fi
    exit 0
fi

if conflict "$name"; then
    printf 'Command %s already belongs to another installation, alias or function.\n' "$name" >&2
    if "$explicit_name"; then die "Choose a free name with --name (for example music-cli)."; fi
    name=music-cli
    if conflict "$name"; then die "music-cli is taken too. Choose a free name with --name NAME."; fi
    printf 'Installing as %s.\n' "$name"
fi

case "$(uname -m)" in
    x86_64|amd64) asset=music-linux-x86_64 ;;
    aarch64|arm64) asset=music-linux-aarch64 ;;
    *) die "No prebuilt binary for this architecture. A manual source build needs Rust, ALSA development packages and may use several GB." ;;
esac

if command -v curl >/dev/null 2>&1; then
    fetch() { curl -fsSL "$1" -o "$2"; }
elif command -v wget >/dev/null 2>&1; then
    fetch() { wget -qO "$2" "$1"; }
else
    die "curl or wget is required."
fi

mkdir -p "$bin_dir"
stage=$(mktemp -d "$bin_dir/.music-cli.XXXXXXXX")
trap 'rm -f -- "$stage"/release.json "$stage"/player "$stage"/sums "$stage"/owner "$stage"/launch; rmdir -- "$stage"' EXIT
trap 'exit 1' HUP INT TERM
fetch "https://api.github.com/repos/$repo/releases/latest" "$stage/release.json" ||
    die "Could not read the latest release metadata."
tag=$(sed -n 's/^[[:space:]]*"tag_name"[[:space:]]*:[[:space:]]*"\([a-zA-Z0-9._-]*\)".*/\1/p' "$stage/release.json")
case "$tag" in ''|.|..|*[!a-zA-Z0-9._-]*) die "Invalid release tag." ;; esac
release="https://github.com/$repo/releases/download/$tag"
fetch "$release/$asset" "$stage/player" ||
    die "No usable $asset in $tag. A manual source build needs Rust, ALSA development packages and may use several GB."

actual=$(hash_file "$stage/player")
[ "${#actual}" -eq 64 ] || die "Could not compute the release SHA-256."
if grep -q '^[[:space:]]*"name"[[:space:]]*:[[:space:]]*"SHA256SUMS"' "$stage/release.json"; then
    fetch "$release/SHA256SUMS" "$stage/sums" || die "Could not download SHA256SUMS."
    expected=$(awk -v asset="$asset" '{ file=$2; sub(/\r$/, "", file); sub(/^\*/, "", file); sub(/^\.\//, "", file); if (file == asset) print tolower($1) }' "$stage/sums")
    [ -n "$expected" ] && [ "$actual" = "$expected" ] ||
        die "SHA-256 mismatch or missing/duplicate checksum for $asset."
else
    printf '%s has no SHA256SUMS asset.\n' "$tag" >&2
fi

chmod 755 "$stage/player"
verify_launch() {
    command -v timeout >/dev/null || die "timeout is required to test the release binary."
    case "$tag" in
        v0.2.0|v0.2.1|v0.3.0|v0.3.1)
            # Old builds interpret --version as a path. Run without a controlling
            # TTY so the expected Rust startup error is captured without a TUI.
            command -v setsid >/dev/null || die "setsid is required to test the legacy release."
            setsid --wait timeout --kill-after=2s 10s "$1" --version </dev/null > "$stage/launch" 2>&1 && return 0
            grep -q '^Error: ' "$stage/launch"
            ;;
        *)
            version=$(timeout --kill-after=2s 10s "$1" --version </dev/null) || return 1
            case "$version" in 'music-cli '*) return 0 ;; *) return 1 ;; esac
            ;;
    esac
}

verify_launch "$stage/player" || die "The release binary could not launch. On Linux, check that the ALSA runtime and a compatible glibc are installed."
target="$bin_dir/$name"
# Recheck after network I/O in case the command appeared while downloading.
if conflict "$name"; then die "Command $name became occupied. Choose another name with --name."; fi
[ ! -L "$target.music-cli.sha256" ] || die "Installation metadata path is a link."
[ ! -e "$target.music-cli.sha256" ] || [ -f "$target.music-cli.sha256" ] ||
    die "Installation metadata path is occupied: $target.music-cli.sha256"
printf '%s\n' "$actual" > "$stage/owner"
if owned "$target"; then hash_file "$target" >> "$stage/owner"; fi
mv -f -- "$stage/owner" "$target.music-cli.sha256"
mv -f -- "$stage/player" "$target"
verify_launch "$target" || die "Installed file could not launch: $target"

printf 'Installed %s at %s\n' "$tag" "$target"
if [ "$(command -v "$name" || :)" = "$target" ]; then
    printf 'Run: %s\n' "$name"
else
    printf 'Run now: "%s"\n' "$target"
    printf 'In your current bash/zsh shell run: export PATH="$HOME/.local/bin:$PATH"; hash -r\n'
    printf 'Then run: %s\n' "$name"
fi
