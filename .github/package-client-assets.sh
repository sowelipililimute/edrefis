#!/usr/bin/env sh

set -eu

dest="$1/assets"
mkdir -p "$dest/gfx"
cp -R client/assets/font "$dest/"
cp client/assets/gfx/{*.png,*.license,REUSE.toml} "$dest/gfx/"
cp -R client/assets/gfx/controls "$dest/gfx/"
cp -R LICENSES "$1/"
