#!/bin/bash
# Bundle whatSnap, its Go backend and the shared libraries a minimal
# Debian or Fedora install may not ship, into one directory with a
# launcher that puts the bundled libraries first.
#
# Usage: tools/linux/bundle-deps.sh [binary] [output-dir]
set -euo pipefail

BIN=${1:-target/release/whatSnap}
OUT=${2:-dist/whatSnap-linux-$(uname -m)}
BACKEND="$(dirname "$BIN")/backend/backend"

mkdir -p "$OUT/lib" "$OUT/backend"
cp "$BIN" "$OUT/whatSnap.bin"
cp "$BACKEND" "$OUT/backend/backend"

# Every library ldd resolves, minus the core C runtime pieces that are
# part of every base install.
ldd "$BIN" | awk '/=> \//{print $3} /^\//{print $1}' | while read -r lib; do
	case "$(basename "$lib")" in
		libc.so.* | libm.so.* | libdl.so.* | libpthread.so.* | librt.so.* | ld-linux*.so.* | libgcc_s.so.*) ;;
		*) cp -L "$lib" "$OUT/lib/" ;;
	esac
done

cat > "$OUT/whatSnap" <<'EOF'
#!/bin/sh
here=$(dirname "$(readlink -f "$0")")
LD_LIBRARY_PATH="$here/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" exec "$here/whatSnap.bin" "$@"
EOF
chmod +x "$OUT/whatSnap" "$OUT/whatSnap.bin" "$OUT/backend/backend"
echo "bundled into $OUT"
