#!/usr/bin/env bash
# Run in a clean, trusted Linux Git checkout or extracted source archive.
# Output is never published automatically.
set -euo pipefail
cd "$(dirname "$0")/.."
test "$(uname -sm)" = "Linux x86_64"
test ! -e release || { echo 'Move the previous release directory first.' >&2; exit 1; }
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
if [ -e .git ]; then
  git diff --exit-code --quiet
  git ls-files -z > "$scratch/files.lst"
else
  find . -mindepth 1 \( -path './release' -o -path './.git' -o -path './frontend/node_modules' -o -path './target' \) -prune \
    -o \( -type f -o -type l \) -print0 | sed -z 's|^\./||' | LC_ALL=C sort -z > "$scratch/files.lst"
fi
python3 -B packaging/audit_release.py --source-only --report "$scratch/source.json" < "$scratch/files.lst"
mkdir "$scratch/src"
xargs -0 cp --parents -t "$scratch/src" -- < "$scratch/files.lst"
(
  cd "$scratch/src"
  find . -mindepth 1 \( -type f -o -type l \) -print0 | sed -z 's|^\./||' | LC_ALL=C sort -z \
    | python3 -B packaging/audit_release.py --source-only --report "$scratch/staged-source.json"
)
cp -R "$scratch/src/frontend" "$scratch/ui"
previous="$scratch/previous.zip"
if [ -n "${RUSTDNS_PREVIOUS_ZIP:-}" ]; then
  cp -- "$RUSTDNS_PREVIOUS_ZIP" "$previous"
else
  curl -fsSL --proto '=https' --proto-redir '=https' \
    https://github.com/touensan/RustDNS/releases/download/v0.1.21/rustdns-linux-x86_64.zip -o "$previous"
fi
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$scratch/target}"
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0
(
  cd "$scratch/src"
  cargo test --workspace --locked
  cargo build --release --locked --bin rustdns
)
(
  cd "$scratch/ui"
  npm ci --include=dev --ignore-scripts --legacy-peer-deps --no-audit --no-fund
  VUE_APP_BASE_API=/prod-api VUE_APP_TITLE=RustDNS NODE_ENV=production npm run build:prod
)
(
  cd "$scratch/src"
  mkdir ../result
  python3 -B packaging/audit_release.py --public-dir ../ui/dist --npm-lock ../ui/package-lock.json \
    --report ../result/audit.json --notices ../NOTICES.md
  python3 -B packaging/package_zip.py --previous "$previous" --manifest packaging/rustsite.json \
    --binary "$CARGO_TARGET_DIR/release/rustdns" --public-dir ../ui/dist --license LICENSE \
    --notices ../NOTICES.md --output ../result/rustdns-linux-x86_64.zip
  cd ../result
  sha256sum rustdns-linux-x86_64.zip >SHA256SUMS
)
mv "$scratch/result" release
