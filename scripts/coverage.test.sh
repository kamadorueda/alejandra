#!/usr/bin/env bash
# Tests scripts/coverage.sh with stub cargo, curl and node (no network, no
# tarpaulin): which commit and branch it uploads, and when it does not.
# Run it with `bash scripts/coverage.test.sh`; scripts/check.sh runs it.
set -euo pipefail

script=$(cd "$(dirname "$0")" && pwd)/coverage.sh
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

mkdir "$tmp/bin" "$tmp/origin" "$tmp/work"
export STUBLOG="$tmp/log"

cat > "$tmp/bin/cargo" << 'STUB'
#!/usr/bin/env bash
echo "cargo $*" >> "$STUBLOG"
mkdir -p coverage
echo "TN:" > coverage/lcov.info
STUB
cat > "$tmp/bin/node" << 'STUB'
#!/usr/bin/env bash
echo "node $*" >> "$STUBLOG"
cat > /dev/null
STUB
# The overview lists $UPLOADED (when set) as an uploaded commit.
cat > "$tmp/bin/curl" << 'STUB'
#!/usr/bin/env bash
case "$*" in
  *overview.json*) echo "{\"commit\":\"${UPLOADED:-none}\"}" ;;
  *upload.mjs*) echo "//" ;;
esac
STUB
chmod +x "$tmp/bin/"*

export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.com
export GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.com
git init -q -b main "$tmp/origin"
git -C "$tmp/origin" commit -q --allow-empty -m "first"
git clone -q "$tmp/origin" "$tmp/work/repo"
mkdir "$tmp/work/repo/scripts"
cd "$tmp/work/repo"
cp "$script" scripts/coverage.sh
printf 'coverage/\n' > .gitignore
export PATH="$tmp/bin:$PATH" COVERAGE_TOKEN=cov_test
failures=0

run() {
  : > "$STUBLOG"
  bash scripts/coverage.sh "$@" > "$tmp/out" 2>&1 || true
}
expect() { # NAME COUNT_OF_cargo COUNT_OF_node
  local cargo node
  cargo=$(grep -c '^cargo' "$STUBLOG" || true)
  node=$(grep -c '^node' "$STUBLOG" || true)
  if [ "$cargo" != "$2" ] || [ "$node" != "$3" ]; then
    echo "FAIL $1: cargo=$cargo node=$node, expected $2 and $3"
    cat "$tmp/out"
    failures=$((failures + 1))
  else
    echo "ok   $1"
  fi
}

run
expect "main, clean: measures and uploads" 1 1
grep -q -- "--branch main" "$STUBLOG" || {
  echo "FAIL branch"
  failures=$((failures + 1))
}
grep -q -- "--commit $(git rev-parse HEAD)" "$STUBLOG" || {
  echo "FAIL commit"
  failures=$((failures + 1))
}

UPLOADED=$(git rev-parse HEAD) run
expect "main, already uploaded: measures, no upload" 1 0

UPLOADED=$(git rev-parse HEAD) run --if-token
expect "--if-token, already uploaded: does nothing" 0 0

COVERAGE_UPLOAD=0 run
expect "COVERAGE_UPLOAD=0: does nothing" 0 0

COVERAGE_TOKEN='' run --if-token
expect "--if-token without a token: does nothing" 0 0

git checkout -q -b feature
run
expect "feature branch: measures, no upload" 1 0
run --if-token
expect "feature branch with --if-token: does nothing" 0 0

git checkout -q main
echo changed >> .gitignore
git add .gitignore
run
expect "main, uncommitted changes: measures, no upload" 1 0
git reset -q --hard

git -C "$tmp/origin" commit -q --allow-empty -m "second"
run --main
expect "--main: measures origin/main in a worktree and uploads" 1 1
grep -q -- "--commit $(git -C "$tmp/origin" rev-parse HEAD)" "$STUBLOG" \
  || {
    echo "FAIL --main commit"
    failures=$((failures + 1))
  }

UPLOADED=$(git -C "$tmp/origin" rev-parse HEAD) run --main
expect "--main, already uploaded: does nothing" 0 0

[ -z "$(git worktree list | sed 1d)" ] \
  || {
    echo "FAIL worktree left behind"
    failures=$((failures + 1))
  }

[ "$failures" = 0 ] || exit 1
