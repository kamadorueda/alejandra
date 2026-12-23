#!/usr/bin/env bash
# Times alejandra against other Nix formatters and linters on nixpkgs.
# The results are published in docs/benchmarks.md.
set -euo pipefail

usage() {
  cat << 'USAGE'
Usage: scripts/benchmark.sh

Fetches the nixpkgs pinned in flake.lock, builds alejandra in release mode,
gets the other tools and hyperfine from that same nixpkgs, and prints the
results as Markdown. It needs git, nix and cargo, and runs on Linux.

Environment variables:
  BENCH_DIR         scratch and results directory
                    (default: ~/.cache/alejandra-benchmark)
  CORPUS            nixpkgs git repository to use (default: $BENCH_DIR/nixpkgs)
  RUNS              timed runs of each command (default: 5)
  MAX_LOAD          before each benchmark, wait until the 1 minute load
                    average is below this (default: do not wait)
  CARGO_TARGET_DIR  where to build alejandra (default: target)
USAGE
}

case ${1-} in
  '') ;;
  -h | --help) usage && exit 0 ;;
  *) usage >&2 && exit 64 ;;
esac

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
bench=${BENCH_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/alejandra-benchmark}
corpus=${CORPUS:-$bench/nixpkgs}
runs=${RUNS:-5}
jobs=$(nproc)
target=${CARGO_TARGET_DIR:-$repo/target}
big=pkgs/development/haskell-modules/hackage-packages.nix

# Only the defaults of each tool
unset ALEJANDRA_CONFIG ALEJANDRA_THREADS

nix() {
  command nix --extra-experimental-features 'nix-command flakes' "$@"
}

rev=$(FLAKE_LOCK=$repo/flake.lock nix eval --raw --impure --expr \
  '(builtins.fromJSON (builtins.readFile (builtins.getEnv "FLAKE_LOCK"))).nodes.nixpkgs.locked.rev')

mkdir -p "$bench/results"
bench=$(cd "$bench" && pwd)
results=$bench/results

if [ ! -d "$corpus/.git" ]; then
  git init -q "$corpus"
fi
if [ "$(git -C "$corpus" rev-parse -q --verify HEAD || true)" != "$rev" ]; then
  git -C "$corpus" fetch -q --depth 1 https://github.com/NixOS/nixpkgs "$rev"
  git -C "$corpus" checkout -q --detach "$rev"
fi
corpus=$(cd "$corpus" && pwd)

echo "Building alejandra" >&2
cargo build --release --locked --quiet --package alejandra_cli \
  --manifest-path "$repo/Cargo.toml" --target-dir "$target"
alejandra=$(cd "$target" && pwd)/release/alejandra

echo "Getting the other tools" >&2
# Prints the path of a program of the pinned nixpkgs
tool() {
  local out path
  out=$(nix build --no-link --print-out-paths \
    "git+file://$corpus?shallow=1&rev=$rev#$1")
  for path in $out; do
    if [ -x "$path/bin/${2:-$1}" ]; then
      echo "$path/bin/${2:-$1}"
      return
    fi
  done
  echo "no program ${2:-$1} in package $1" >&2
  return 1
}
nixfmt=$(tool nixfmt)
nixpkgs_fmt=$(tool nixpkgs-fmt)
statix=$(tool statix)
deadnix=$(tool deadnix)
hyperfine=$(tool hyperfine)

# Every tool reads the same files: a copy of the tracked .nix files, without
# .git or .gitignore files. $work is only used through relative paths.
work=$bench/work
rm -rf "$work"
mkdir -p "$work/pristine"
(cd "$corpus" && git ls-files -z '*.nix' | xargs -0 cp --parents -t "$work/pristine")
chmod -R u+w "$work/pristine"
cd "$work"
# Largest first, like alejandra does, so that no worker of xargs
# is left with a big file at the end
(cd pristine && find . -type f -printf '%s\t%p\0' | sort -zrn | cut -z -f2-) > files
grep -zvxF "./$big" files > files-small
count=$(tr -cd '\0' < files | wc -c)

xargs_all="xargs -0 -P $jobs"
a_check="'$alejandra' --check ."
f_check="$xargs_all -n 8 '$nixfmt' --check < ../files"
p_check="$xargs_all -n 8 '$nixpkgs_fmt' --check < ../files"
a_write="'$alejandra' ."
f_write="$xargs_all -n 8 '$nixfmt' < ../files"
p_write="$xargs_all -n 8 '$nixpkgs_fmt' < ../files"
a_lint="'$alejandra' lint ."
s_lint="$xargs_all -n 1 '$statix' check -o errfmt < ../files"
s_lint_one="'$statix' check -o errfmt ."
d_lint="$xargs_all -n 8 '$deadnix' --fail < ../files"
a_lint_small="'$alejandra' lint --exclude ./$big ."
s_lint_small="'$statix' check -o errfmt -i '$big' ."
d_lint_small="$xargs_all -n 8 '$deadnix' --fail < ../files-small"

wait_idle() {
  [ -n "${MAX_LOAD-}" ] || return 0
  until awk -v max="$MAX_LOAD" '{ exit !($1 < max) }' /proc/loadavg; do
    sleep 10
  done
}

# Runs a command on a fresh copy and prints how many files it rewrote.
# Exit statuses other than "problems found" stop the script.
rewritten() {
  local status=0
  rm -rf tree && cp -a pristine tree
  (cd tree && sh -c "$1") > "$results/last.log" 2>&1 || status=$?
  case $status in
    0 | 1 | 2 | 123) ;;
    *) echo "failed with status $status: $1" >&2 && return 1 ;;
  esac
  { diff -rq pristine tree || true; } | wc -l
}

echo "Verifying the commands" >&2
a_rewritten=$(rewritten "$a_write")
f_rewritten=$(rewritten "$f_write")
p_rewritten=$(rewritten "$p_write")
for command in "$a_lint" "$s_lint" "$s_lint_one" "$d_lint"; do
  [ "$(rewritten "$command")" -eq 0 ]
done

# measure TITLE NAME COMMAND [NAME COMMAND]...
# Each command runs in the directory "tree", a copy of the files.
measure() {
  local title=$1 args=()
  shift
  while [ $# -gt 0 ]; do
    args+=(--command-name "$1" "cd tree && $2")
    shift 2
  done
  rm -rf tree && cp -a pristine tree && sync
  wait_idle
  echo "Measuring: $title (load: $(cut -d ' ' -f 1-3 /proc/loadavg))" >&2
  "$hyperfine" -S --warmup 1 --runs "$runs" --style basic \
    --metrics time_wall_clock:s \
    --ignore-failure=1,2,123 ${prepare:+--prepare "$prepare"} \
    --export-markdown "$results/$title.md" \
    --export-json "$results/$title.json" "${args[@]}" >&2
}

prepare=
measure check \
  "alejandra" "$a_check" \
  "nixfmt" "$f_check" \
  "nixpkgs-fmt" "$p_check"

prepare="rm -rf tree && cp -a pristine tree && sync"
measure in-place \
  "alejandra" "$a_write" \
  "nixfmt" "$f_write" \
  "nixpkgs-fmt" "$p_write"

prepare=
measure lint \
  "alejandra lint" "$a_lint" \
  "statix, one process per file" "$s_lint" \
  "statix, one process" "$s_lint_one" \
  "deadnix" "$d_lint"

measure lint-without-hackage \
  "alejandra lint" "$a_lint_small" \
  "statix, one process" "$s_lint_small" \
  "deadnix" "$d_lint_small"

{
  echo "## Environment"
  echo
  echo "- CPUs: $jobs ($(sed -n 's/^model name[^:]*: //p' /proc/cpuinfo | head -n 1))"
  echo "- RAM: $(awk '/^MemTotal/ { printf "%.0f GiB", $2 / 1048576 }' /proc/meminfo)"
  echo "- Kernel: $(uname -sr)"
  echo "- nixpkgs: $rev, $count .nix files"
  echo "- alejandra: commit $(git -C "$repo" rev-parse --short HEAD), $("$alejandra" --version), $(rustc --version)"
  echo "- nixfmt: $("$nixfmt" --version)"
  echo "- nixpkgs-fmt: $("$nixpkgs_fmt" --version)"
  # statix has no --version
  version=${statix%/bin/statix}
  echo "- statix: ${version##*-statix-}"
  echo "- deadnix: $("$deadnix" --version)"
  echo "- hyperfine: $("$hyperfine" --version)"
  echo "- Runs: $runs of each command, after 1 warmup run"
  echo "- Files rewritten in-place: alejandra $a_rewritten, nixfmt $f_rewritten, nixpkgs-fmt $p_rewritten"
  for title in check in-place lint lint-without-hackage; do
    echo
    echo "## $title"
    echo
    cat "$results/$title.md"
  done
} | tee "$results/results.md"

rm -rf "$work"
