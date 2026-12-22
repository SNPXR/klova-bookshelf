#!/bin/sh
set -eu
BASE="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
if [ ! -x "$BASE/bin/klova-bookshelf" ]; then
  echo "KLOVA Bookshelf binary is missing. Reinstall the package."
  exit 1
fi
exec "$BASE/bin/klova-bookshelf"
