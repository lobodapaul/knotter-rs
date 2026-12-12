#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p dist
cargo build --release --locked --target x86_64-pc-windows-gnu
makensis packaging/setup.nsi
