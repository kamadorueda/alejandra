#!/usr/bin/env bash
# Runs the tests of the repository, then (best effort) measures the coverage
# and uploads it to Utilarium Coverage, as scripts/coverage.sh does.
# Runners that can decrypt scripts/coverage-token.sops.yaml (or have
# COVERAGE_TOKEN) upload on every run; others only run the tests.
# It uploads only for a clean HEAD on main (see scripts/coverage.sh).
# The upload never fails this script. COVERAGE_UPLOAD=0 turns it off.
# Run it with `nix run .#test`.
set -euo pipefail

root=$(git rev-parse --show-toplevel)
cd "$root"

cargo test --workspace
cargo test --manifest-path src/alejandra_wasm/Cargo.toml

echo "--- coverage"
bash scripts/coverage.sh --if-token || echo "coverage failed, ignoring"
