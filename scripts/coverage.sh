#!/usr/bin/env bash
# Measures the test coverage with cargo-tarpaulin (report: coverage/lcov.info)
# and uploads it to Utilarium Coverage, which feeds the coverage badge.
# Run it with `nix run .#coverage`. `nix run .#test` and `nix run .#check`
# run it at their end.
#
# Which commit is uploaded:
#   default  HEAD, only when it is on the branch main (or master) and the
#            working tree is clean, so the data matches a commit of main.
#            Another branch only measures: its commits get new ids when
#            they are rebased onto main.
#   --main   catch-up: the tip of origin/main, measured in a throwaway
#            worktree, whatever you have checked out. It does nothing when
#            Coverage already has that commit. Run it after main moves.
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

mode='head'
if_token=0
for arg in "$@"; do
  case "$arg" in
    --main) mode=main ;;
    --if-token) if_token=1 ;;
    *)
      echo "Usage: scripts/coverage.sh [--main] [--if-token]" >&2
      exit 2
      ;;
  esac
done

root=$(git rev-parse --show-toplevel)
cd "$root"

base_url=${COVERAGE_URL:-https://coverage.utilarium.app}
repo=kamadorueda/alejandra

find_token() {
  if [ -n "${COVERAGE_TOKEN:-}" ]; then
    printf '%s' "$COVERAGE_TOKEN"
  elif command -v sops > /dev/null; then
    sops decrypt --extract '["upload_token"]' \
      scripts/coverage-token.sops.yaml 2> /dev/null || true
  fi
}

# True when Coverage already lists the commit (its newest uploads are public).
already_uploaded() {
  curl -fsS --max-time 20 \
    "$base_url/api/v1/public/$repo/overview.json" 2> /dev/null \
    | grep -q "\"commit\":\"$1\""
}

# measure DIR: the report goes to DIR/coverage/lcov.info
measure() {
  (cd "$1" && cargo tarpaulin --engine llvm --workspace --out Lcov --output-dir coverage)
}

# upload DIR COMMIT BRANCH MESSAGE
upload() {
  local dir=$1 commit=$2 branch=$3 message=$4
  curl -fsSL --max-time 60 "$base_url/upload.mjs" \
    | COVERAGE_TOKEN="$token" COVERAGE_URL="$base_url" node - \
      --file "$dir/coverage/lcov.info" --root "$dir" --flag default \
      --commit "$commit" --branch "$branch" --message "$message" \
    || echo "coverage upload failed, ignoring"
}

token=$(find_token || true)

if [ "$if_token" = "1" ] && [ -z "$token" ]; then
  echo "--- coverage: no token, skipping"
  exit 0
fi

if [ "$mode" = "main" ]; then
  if [ -z "$token" ]; then
    echo "No coverage token (COVERAGE_TOKEN), skipping the catch-up"
    exit 0
  fi
  git fetch --quiet origin main || {
    echo "coverage: cannot fetch origin/main, skipping"
    exit 0
  }
  commit=$(git rev-parse origin/main)
  if already_uploaded "$commit"; then
    echo "--- coverage: $commit is already uploaded, nothing to do"
    exit 0
  fi
  work=$(mktemp -d)
  trap 'git worktree remove --force "$work" > /dev/null 2>&1 || true; rm -rf "$work"' EXIT
  git worktree add --detach "$work" "$commit" > /dev/null
  measure "$work"
  upload "$work" "$commit" main "$(git log -1 --format=%s "$commit")"
  exit 0
fi

# Why this run would not upload (empty when it would).
skip_reason=
branch=$(git rev-parse --abbrev-ref HEAD)
commit=$(git rev-parse HEAD)
if [ "$branch" != "main" ] && [ "$branch" != "master" ]; then
  skip_reason="branch $branch is not main (scripts/coverage.sh --main uploads main)"
elif [ -n "$(git status --porcelain --untracked-files=no)" ]; then
  skip_reason="the working tree has uncommitted changes"
elif [ -n "$token" ] && already_uploaded "$commit"; then
  skip_reason="$commit is already uploaded"
fi

# With --if-token nobody asked for a report, so do not measure for nothing.
if [ "$if_token" = "1" ] && [ -n "$skip_reason" ]; then
  echo "--- coverage: $skip_reason, skipping"
  exit 0
fi

measure "$root"

if [ -z "$token" ]; then
  echo "No coverage token (COVERAGE_TOKEN), skipping the coverage upload"
  exit 0
fi
if [ -n "$skip_reason" ]; then
  echo "coverage: $skip_reason, not uploading"
  exit 0
fi
upload "$root" "$commit" "$branch" "$(git log -1 --format=%s)"
