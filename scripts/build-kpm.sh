#!/bin/sh
set -eu
ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
TARGET=armv7-unknown-linux-musleabihf

command -v cargo >/dev/null 2>&1 || { echo "cargo is required; install Rust first." >&2; exit 1; }
command -v python3 >/dev/null 2>&1 || { echo "python3 is required." >&2; exit 1; }
command -v curl >/dev/null 2>&1 || { echo "curl is required to fetch kpm-helper.py." >&2; exit 1; }
cargo zigbuild --version >/dev/null 2>&1 || {
  echo "cargo-zigbuild is missing. Install it with: cargo install cargo-zigbuild --locked" >&2
  exit 1
}

cd "$ROOT/app"
cargo zigbuild --release --target "$TARGET"
BINARY="$ROOT/app/target/$TARGET/release/klova-bookshelf"
test -x "$BINARY" || { echo "Build completed without the expected executable: $BINARY" >&2; exit 1; }

cd "$ROOT"
rm -rf dist
mkdir -p dist/kpm-package/bin dist/out
python3 -m json.tool kpm-package/manifest.json >/dev/null
cp -a kpm-package/. dist/kpm-package/
cp "$BINARY" dist/kpm-package/bin/
chmod +x dist/kpm-package/bin/klova-bookshelf dist/kpm-package/*.sh

if [ ! -f kpm-helper.py ]; then
  curl -fsSL https://raw.githubusercontent.com/KindleModding/KPM/main/kpm-helper.py -o kpm-helper.py
fi
python3 kpm-helper.py package pack dist/kpm-package dist/out
PACKAGE="$(find dist/out -maxdepth 1 -type f -name '*.kpkg' -print -quit)"
test -n "$PACKAGE" || { echo "KPM helper did not produce a .kpkg file." >&2; exit 1; }
echo "KLOVA package created: $PACKAGE"
