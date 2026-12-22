#!/bin/sh
set -eu
ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
TARGET=armv7-unknown-linux-musleabihf
cd "$ROOT/app"
cargo zigbuild --release --target "$TARGET"
cd "$ROOT"
rm -rf dist && mkdir -p dist/kpm-package/bin dist/out
cp -a kpm-package/. dist/kpm-package/
cp "app/target/$TARGET/release/klova-bookshelf" dist/kpm-package/bin/
chmod +x dist/kpm-package/bin/klova-bookshelf dist/kpm-package/*.sh
if [ ! -f kpm-helper.py ]; then curl -fsSL https://raw.githubusercontent.com/KindleModding/KPM/main/kpm-helper.py -o kpm-helper.py; fi
python3 kpm-helper.py package pack dist/kpm-package dist/out
