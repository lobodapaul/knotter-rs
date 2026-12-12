#!/bin/sh
set -eu
cd "$(dirname "$0")"
src=$(realpath "$1/src")
flags="${QT_FLAGS:-$(pkg-config --cflags Qt5Widgets)}"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
for h in graph_item edge node; do
    "${MOC:-moc}" $flags -I"$src" -I"$src/graph" "$src/graph/$h.hpp" -o "$out/moc_$h.cpp"
done
c++ -O3 -std=c++17 -fPIC -DQT_NO_DEBUG -DHAS_QT_4_8=1 -I. -I"$src" -I"$src/graph" $flags original.cpp "$src"/graph/*.cpp "$out"/moc_*.cpp ${QT_LIBS:-$(pkg-config --libs Qt5Widgets)} -o original-bench
