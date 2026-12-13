#!/bin/sh
# Run on x86_64 Debian with cargo, binutils and dpkg-deb installed.
set -eu
cd "$(dirname "$0")/.."
mkdir -p dist
if [ -n "${COMPAT:-}" ]; then
    cargo rustc --locked --release -- -L "native=$COMPAT"
else
    cargo build --locked --release
fi
binary=target/release/knotter-rs
glibc=$(readelf -V "$binary" | sed -n 's/.*Name: GLIBC_\([0-9.]*\) .*/\1/p' | sort -V | tail -1)
test -n "$glibc"
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
chmod 755 "$root"
mkdir -p "$root/DEBIAN" "$root/usr/share/doc/knotter-rs/examples"
cat >"$root/DEBIAN/control" <<CONTROL
Package: knotter-rs
Version: 0.3.0-1
Architecture: amd64
Section: graphics
Priority: optional
Maintainer: Paul Loboda <368368701+lobodapaul@users.noreply.github.com>
Depends: libc6 (>= $glibc), libgcc-s1, libegl1, libgl1, libx11-6, libx11-xcb1, libxcb1, libxcursor1, libxrandr2, libxi6, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0
Description: Native Rust desktop editor for Celtic knots
 Design woven artwork with editable graphs, generate patterns,
 read Knotter projects and export PNG, SVG and EPS files.
CONTROL
install -Dm755 "$binary" "$root/usr/bin/knotter-rs"
for size in 16 24 32 48 64 128 256; do
    install -Dm644 "assets/knotter-$size.png" "$root/usr/share/icons/hicolor/${size}x${size}/apps/knotter-rs.png"
done
install -Dm644 assets/knotter.png "$root/usr/share/icons/hicolor/512x512/apps/knotter-rs.png"
install -Dm644 packaging/knotter-rs.desktop "$root/usr/share/applications/knotter-rs.desktop"
install -Dm644 packaging/knotter-rs.xml "$root/usr/share/mime/packages/knotter-rs.xml"
doc="$root/usr/share/doc/knotter-rs"
install -m644 COPYING AUTHORS THIRD-PARTY.txt README.md "$doc/"
install -m644 examples/*.knot "$doc/examples/"
cat >"$doc/copyright" <<'NOTICE'
Knotter RS 0.3.0 is the Rust edition of Knotter created by Paul Loboda in 2026.
Original Knotter by Mattia Basaglia, copyright 2012–2020 Mattia Basaglia.
Source https://gitlab.com/mattbas/Knotter at fb8f1457c42d40df523860bb1cda55eca609f3b9
Distributed under GPL-3.0-or-later. See COPYING, AUTHORS and THIRD-PARTY.txt.
NOTICE
dpkg-deb --root-owner-group -Zxz -z6 --build "$root" dist/knotter-rs_0.3.0-1_amd64.deb
