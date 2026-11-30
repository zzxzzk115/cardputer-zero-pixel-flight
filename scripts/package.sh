#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
pkg=cardputer-zero-pixel-flight
bin=mirui-pixel-flight
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml)
if [ "$(dpkg --print-architecture)" != arm64 ]; then
    echo "Build this package on an arm64 Debian system." >&2
    exit 1
fi
cargo build --locked --release
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
launch="$stage/usr/share/APPLaunch"
docs="$stage/usr/share/doc/$pkg"
install -Dm755 "${CARGO_TARGET_DIR:-target}/release/$bin" "$launch/bin/$bin"
install -Dm644 packaging/mirui-pixel-flight.desktop "$launch/applications/$bin.desktop"
install -Dm644 packaging/launcher.png "$launch/share/images/$bin.png"
install -d "$docs"
install -m644 README.md README.zh-CN.md "$docs/"
install -Dm644 LICENSE "$docs/copyright"
install -Dm644 assets/pixel-flight/CREDITS.md "$docs/audio-credits.md"
install -d "$docs/licenses" "$stage/DEBIAN" dist
install -m644 licenses/*.txt "$docs/licenses/"
python3 scripts/dependency-notices.py "$docs/licenses/crates"
sed "s/@VERSION@/$version/" packaging/control.in > "$stage/DEBIAN/control"
out="dist/${pkg}_${version}_arm64.deb"
dpkg-deb --root-owner-group -Zxz --build "$stage" "$out"
dpkg-deb --info "$out"
dpkg-deb --contents "$out"
sha256sum "$out"
