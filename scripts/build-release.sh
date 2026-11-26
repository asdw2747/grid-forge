#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

version="$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)"
windows_target="x86_64-pc-windows-msvc"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT

for tool in cargo cargo-xwin appimagetool llvm-readobj tar zip; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "ERROR: required release tool '$tool' is not installed or not on PATH." >&2
        exit 1
    fi
done

echo "==> Formatting"
cargo fmt --check
echo "==> Clippy"
cargo clippy --all-targets -- -D warnings
echo "==> Tests"
cargo test
echo "==> Linux release"
cargo build --release
echo "==> Linux AppImage"
./scripts/build-appimage.sh
echo "==> Windows static-CRT release"
cargo xwin build --release --target "$windows_target"

exe="target/${windows_target}/release/grid-forge.exe"
if llvm-readobj --coff-imports "$exe" 2>/dev/null | grep -Eiq 'VCRUNTIME|MSVCP'; then
    echo "ERROR: Windows binary still imports the dynamic VC runtime." >&2
    exit 1
fi
echo "Windows binary has no dynamic VC runtime imports."

mkdir -p dist
cp "$exe" "dist/GridForge-${version}-windows-x86_64.exe"
linux_dir="$stage/gridforge-${version}-linux-x86_64"
windows_dir="$stage/gridforge-${version}-windows-x86_64"
mkdir -p "$linux_dir/assets" "$linux_dir/packaging" "$windows_dir"

cp target/release/grid-forge "$linux_dir/"
cp LICENSE README.md THIRD_PARTY_NOTICES.md "$linux_dir/"
cp assets/icon.png "$linux_dir/assets/"
cp packaging/grid-forge.desktop packaging/grid-forge.appdata.xml "$linux_dir/packaging/"

cp "$exe" "$windows_dir/"
cp LICENSE README.md THIRD_PARTY_NOTICES.md "$windows_dir/"
cp assets/icon.png "$windows_dir/"

tar -C "$linux_dir" -czf "dist/GridForge-${version}-linux-x86_64.tar.gz" .
zip -q -j "dist/GridForge-${version}-windows-x86_64.zip" \
    "$windows_dir/grid-forge.exe" "$windows_dir/LICENSE" \
    "$windows_dir/README.md" "$windows_dir/THIRD_PARTY_NOTICES.md" \
    "$windows_dir/icon.png"

echo "Release archives written to dist/"
ls -lh dist/
