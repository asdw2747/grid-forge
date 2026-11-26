#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

version="$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)"
binary="${1:-target/release/grid-forge}"
appdir="target/appimage/GridForge.AppDir"
output="dist/GridForge-${version}-x86_64.AppImage"

if [[ ! -x "$binary" ]]; then
    echo "Missing Linux binary: $binary" >&2
    echo "Build the release binary first with: cargo build --release" >&2
    exit 1
fi
if ! command -v appimagetool >/dev/null 2>&1; then
    echo "appimagetool is required to build the AppImage." >&2
    exit 1
fi

rm -rf "$appdir"
install -Dm755 "$binary" "$appdir/usr/bin/grid-forge"
install -Dm644 assets/icon.png \
    "$appdir/usr/share/icons/hicolor/512x512/apps/grid-forge.png"
install -Dm644 packaging/grid-forge.desktop \
    "$appdir/usr/share/applications/grid-forge.desktop"
install -Dm644 packaging/grid-forge.appdata.xml \
    "$appdir/usr/share/metainfo/grid-forge.appdata.xml"
install -Dm644 packaging/grid-forge.desktop "$appdir/grid-forge.desktop"
install -Dm644 assets/icon.png "$appdir/grid-forge.png"
ln -s grid-forge.png "$appdir/.DirIcon"

cat > "$appdir/AppRun" <<'EOF'
#!/bin/sh
HERE="$(cd "$(dirname "$0")" && pwd)"
exec "$HERE/usr/bin/grid-forge" "$@"
EOF
chmod 755 "$appdir/AppRun"

mkdir -p dist
ARCH=x86_64 appimagetool --no-appstream "$appdir" "$output"
chmod 755 "$output"
echo "AppImage: $output"
