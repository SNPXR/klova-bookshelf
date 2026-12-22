#!/bin/sh
set -eu
mkdir -p /mnt/us/books/KlovaBookshelf/Library
mkdir -p /mnt/us/books/KlovaBookshelf/cache/spine-labels
SCRIPTLET="/mnt/us/documents/KLOVA Bookshelf.sh"
cat > "$SCRIPTLET" <<'EOF'
#!/bin/sh
/var/local/kmc/bin/kpm launch klova-bookshelf
EOF
chmod +x "$SCRIPTLET"
echo "KLOVA Bookshelf installed. Launch it from KLOVA Bookshelf.sh on the Kindle home screen."
