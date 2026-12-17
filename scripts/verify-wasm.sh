#!/usr/bin/env bash
# Rebuild the contract and compare it with the published hash.
#
#   ./scripts/verify-wasm.sh
#   STELLAR=/path/to/stellar ./scripts/verify-wasm.sh
set -euo pipefail
cd "$(dirname "$0")/.."

EXPECTED_SHA256="94d2e132de909dcd4e78d3d944126eb5ec21e0166955eebf0845370f54db8614"
CLI_VERSION="27.1.0"
STELLAR="${STELLAR:-stellar}"
WASM="target/wasm32v1-none/release/permission55.wasm"

# The CLI writes its own version into the wasm, so another version cannot
# reproduce the hash.
found="$("$STELLAR" --version | awk 'NR==1 {print $2}')"
if [ "$found" != "$CLI_VERSION" ]; then
  echo "stellar-cli $CLI_VERSION is required, found $found. Set STELLAR to its path." >&2
  exit 1
fi

"$STELLAR" contract build --package permission55 --locked

actual="$(shasum -a 256 "$WASM" | cut -d' ' -f1)"
if [ "$actual" != "$EXPECTED_SHA256" ]; then
  echo "MISMATCH" >&2
  echo "  expected $EXPECTED_SHA256" >&2
  echo "  built    $actual" >&2
  exit 1
fi
echo "OK  $actual  $WASM"
