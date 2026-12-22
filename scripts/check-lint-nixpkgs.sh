#!/usr/bin/env bash
# Runs `alejandra lint` on nixpkgs and checks that the linter keeps its
# promise: no noise.
set -euo pipefail

usage() {
  cat << 'USAGE'
Usage: scripts/check-lint-nixpkgs.sh [options] [PATH...]

Lints a copy of nixpkgs and reports:
  - files that the linter cannot read (an error, not a lint problem)
  - hits of the rules that have no hit in nixpkgs today. A hit is a new
    false positive, or a new real problem: read it, then fix the rule
    or the baseline in this script
  - problems that `lint --fix` leaves when it runs a second time
    (the fix must be complete and stable)
  - the number of hits of every rule, for the record

PATH is a file or directory relative to nixpkgs (default: all of nixpkgs).

Options:
  --linter BIN    alejandra binary (default: `nix build` of this repository)
  --nixpkgs DIR   nixpkgs checkout (default: the one pinned in flake.lock)
  -h, --help      show this help

Exits with status 1 on any failure.
USAGE
}

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
linter=
nixpkgs=
paths=()

# Rules without a hit in nixpkgs (measured on 2026-12-12)
quiet_rules=(
  undefined-variable
  duplicate-attribute
  unquoted-uri
  legacy-let
  fetch-fake-hash
  fetch-weak-hash
  fetch-git-no-rev
  unused-with
  useless-rec
  double-negation
  identical-operands
  recursive-binding
  empty-inherit
  duplicate-argument
  non-bool-condition
  redundant-with
  overridden-attribute
  invalid-interpolation
)

while [ $# -gt 0 ]; do
  case $1 in
    --linter) linter=$2 && shift 2 ;;
    --nixpkgs) nixpkgs=$2 && shift 2 ;;
    -h | --help) usage && exit 0 ;;
    --) shift && paths+=("$@") && break ;;
    -*) echo "Unknown option: $1" >&2 && usage >&2 && exit 64 ;;
    *) paths+=("$1") && shift ;;
  esac
done

if [ -z "$linter" ]; then
  echo "Building alejandra with nix"
  out=$(nix --extra-experimental-features 'nix-command flakes' build \
    --no-link --print-out-paths "$repo")
  linter=$out/bin/alejandra
fi

if [ -z "$nixpkgs" ]; then
  echo "Fetching the nixpkgs pinned in flake.lock"
  nixpkgs=$(nix --extra-experimental-features 'nix-command flakes' eval \
    --raw --impure --expr "
      let lock = builtins.fromJSON (builtins.readFile $repo/flake.lock);
      in (builtins.fetchTree lock.nodes.nixpkgs.locked).outPath
    ")
fi

[ ${#paths[@]} -gt 0 ] || paths=(.)

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

mkdir -p "$work/files"
(
  cd "$nixpkgs"
  find "${paths[@]}" -name '*.nix' -type f -print0 \
    | xargs -0 --no-run-if-empty cp --parents -t "$work/files"
)
chmod -R u+w "$work/files"
echo "Linting $(find "$work/files" -type f | wc -l) files from $nixpkgs"

failed=0

# exit 2 means "problems found", that is expected. 1 is an error.
status=0
"$linter" lint --no-gitignore -q "$work/files" \
  > "$work/hits.txt" 2> "$work/errors.txt" || status=$?
if [ "$status" -ne 0 ] && [ "$status" -ne 2 ]; then
  echo "The linter failed (exit $status):"
  sed 's/^/  /' "$work/errors.txt"
  failed=1
fi

echo
echo "Hits per rule"
awk -F': ' '{ print $2 }' "$work/hits.txt" | sort | uniq -c | sort -rn \
  | sed 's/^/  /'

echo
for rule in "${quiet_rules[@]}"; do
  if grep -q ": $rule: " "$work/hits.txt"; then
    echo "Rule $rule has hits, it had none:"
    grep ": $rule: " "$work/hits.txt" | sed "s|$work/files/||; s/^/  /"
    failed=1
  fi
done

# The fixes must be complete and stable
"$linter" lint --no-gitignore --fix -q "$work/files" > /dev/null 2>&1 || true
status=0
"$linter" lint --no-gitignore -q "$work/files" \
  > "$work/after.txt" 2>&1 || status=$?
if [ "$status" -eq 1 ]; then
  echo "Files do not parse after --fix:"
  sed 's/^/  /' "$work/after.txt"
  failed=1
fi
fixable=$(grep -c '(fixable)' "$work/after.txt" || true)
if [ "$fixable" -ne 0 ]; then
  echo "Problems that --fix leaves when it runs a second time: $fixable"
  grep '(fixable)' "$work/after.txt" | sed "s|$work/files/||; s/^/  /"
  failed=1
fi

if [ "$failed" -ne 0 ]; then
  echo "Failed"
  exit 1
fi
echo "Passed"
