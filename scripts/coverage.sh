#!/usr/bin/env bash
# Measures the test coverage with cargo-tarpaulin (report: coverage/lcov.info)
# and uploads it to Utilarium Coverage, which feeds the coverage badge.
# Run it with `nix run .#coverage`. `nix run .#check` runs it at its end.
#
# The upload is best effort and never fails this script. The token comes from:
#   1. COVERAGE_TOKEN, or else
#   2. scripts/coverage-token.sops.yaml (encrypted with age, recipients in
#      .sops.yaml), when `sops` is installed and the runner has a key for it.
# With no token the upload is skipped. The token is never printed.
#
# --if-token: do nothing at all (no coverage run) when there is no token.
# COVERAGE_UPLOAD=0: do nothing at all (opt out).
set -euo pipefail

if [ "${COVERAGE_UPLOAD:-1}" = "0" ]; then
  echo "--- coverage: COVERAGE_UPLOAD=0, skipping"
  exit 0
fi

root=$(git rev-parse --show-toplevel)
cd "$root"

find_token() {
  if [ -n "${COVERAGE_TOKEN:-}" ]; then
    printf '%s' "$COVERAGE_TOKEN"
  elif command -v sops > /dev/null; then
    sops decrypt --extract '["upload_token"]' \
      scripts/coverage-token.sops.yaml 2> /dev/null || true
  fi
}

token=$(find_token || true)

if [ "${1:-}" = "--if-token" ] && [ -z "$token" ]; then
  echo "--- coverage: no token, skipping"
  exit 0
fi

cargo tarpaulin --engine llvm --workspace --out Lcov --output-dir coverage

if [ -z "$token" ]; then
  echo "No coverage token (COVERAGE_TOKEN), skipping the coverage upload"
  exit 0
fi

curl -fsSL https://coverage.utilarium.app/upload.mjs \
  | COVERAGE_TOKEN="$token" node - --file coverage/lcov.info --flag default \
  || echo "coverage upload failed, ignoring"
