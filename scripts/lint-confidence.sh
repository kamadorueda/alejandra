#!/usr/bin/env bash
# Counts the hits of every `alejandra lint` rule on nixpkgs and on other
# public Nix repositories, and prints seeded random samples to review.
# The numbers in docs/lint-confidence.md come from this script.
set -euo pipefail

usage() {
  cat << 'USAGE'
Usage: scripts/lint-confidence.sh [options]

Prints a table with the hits of every rule. The corpus is read only.

Options:
  --linter BIN    alejandra binary (default: `nix build` of this repository)
  --nixpkgs DIR   nixpkgs checkout (default: the one pinned in flake.lock)
  --others DIR    directory with one other repository per subdirectory
  --clone-others DIR
                  fetch the pinned repositories into DIR and use it as --others
  --sample N      also print N random hits of every rule, per corpus
  --seed S        seed of the sample, a number (default: 1)
  --rule RULE     only this rule
  -h, --help      show this help

Files under a directory named `materialized` are counted apart: they are
written by a tool that adds no header that says so.
USAGE
}

# The repositories of the second corpus, at the revisions that were measured
repos=(
  'DeterminateSystems/nix-installer 381accc7b5480b7b019552bcd73825a79ede664f'
  'Mic92/sops-nix 031cadb3ecf121a36c6808fd920bc7475e4215e7'
  'Misterio77/nix-config 199ee1efc019c3d615153de495868d34466289ba'
  'NixOS/hydra a53d2ab1b70a239ba5f2573b992eb8fa0ad2f6a8'
  'NixOS/nix 1e58ec10a440517a3ff81decac8d501f369ac3d6'
  'NixOS/nixos-hardware aad6797258890a23f1199530403b552d09c75ac6'
  'NixOS/templates 3348e5b68b7a53c1ef9d20605c3cad169f65899a'
  'cachix/devenv 16e9fae1ebbb34c5a8d5a80722a89ad012d45ce5'
  'cachix/git-hooks.nix 98ad280009bf252197b1ea9f47830b1792c48659'
  'danth/stylix e58bc9045048a20e8e69198b698924c3eac045e5'
  'hercules-ci/flake-parts 63bf28d1422cb81de4e64a29cb4c7b92ca5d97fc'
  'hyprwm/Hyprland 34a022239b08a9b62b02cf1edba0ade660db2e10'
  'input-output-hk/haskell.nix 92f0e1e3923aaf3c0cefa6018420da364ddf2dc1'
  'ipetkov/crane d34be037e76a38deabf3b0e5605781e667f806f0'
  'nix-community/disko 2e99380b326b8007a24c3ab27551a9de8c652e1c'
  'nix-community/emacs-overlay 7f58c21abde494d52a3b6f6b49a12d9b65c297c2'
  'nix-community/fenix 757b2ac18143970ba45009f8d809ea76bcc59f10'
  'nix-community/home-manager 2bceff1495c3d01fd16f646361c7916b4c1a577c'
  'nix-community/impermanence 2d2055b71d42671d37737ca52deb45851d4ed51b'
  'nix-community/lanzaboote 0780d2a09dc4b658c0a18194533eea1458a18e9a'
  'nix-community/naersk 16019d3366f609c2fe854f37c7adc62b35090ff2'
  'nix-community/nixos-anywhere d4613c2d04de3d3e0208f8dc1fcbdd0b655b3d4a'
  'nix-community/nixos-generators 8946737ff703382fda7623b9fab071d037e897d5'
  'nix-community/nixvim 7a670a66c735f4d27b61975625582d535ae85644'
  'nix-community/plasma-manager d6a5bbf2124e734318b295fc6ed482611bf210dc'
  'nix-community/poetry2nix ce2369db77f45688172384bbeb962bc6c2ea6f94'
  'nix-community/srvos bcaa6266427d0390704e6c72058037130a656864'
  'nix-darwin/nix-darwin b5cf18e386c429d26c9e53d47b03da68cf2121a0'
  'numtide/devshell 9e29c63dde99a2d80c94b3d024c9768c01544558'
  'numtide/treefmt-nix a6b1779a5e91ce6f4533c1dba3317c5f2d71510a'
  'oxalica/rust-overlay 89ad41d86bb5421d52198948dcbaf30279c071cc'
  'ryantm/agenix 60b6a60f2503f93d131b74c2f7f8600dc6ffbb28'
  'serokell/deploy-rs 0dda8bf218e333833cb7490fab343f86c5e26237'
  'zhaofengli/colmena 726d62dec974a561c313d5410fb16daea23b77ad'
)

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
linter=
nixpkgs=
others=
clone=
sample=0
seed=1
only=

while [ $# -gt 0 ]; do
  case $1 in
    --linter) linter=$2 && shift 2 ;;
    --nixpkgs) nixpkgs=$2 && shift 2 ;;
    --others) others=$2 && shift 2 ;;
    --clone-others) clone=$2 && others=$2 && shift 2 ;;
    --sample) sample=$2 && shift 2 ;;
    --seed) seed=$2 && shift 2 ;;
    --rule) only=$2 && shift 2 ;;
    -h | --help) usage && exit 0 ;;
    *) echo "Unknown argument: $1" >&2 && usage >&2 && exit 64 ;;
  esac
done

flake() {
  nix --extra-experimental-features 'nix-command flakes' "$@"
}

if [ -z "$linter" ]; then
  echo "Building alejandra with nix" >&2
  linter=$(flake build --no-link --print-out-paths "$repo")/bin/alejandra
fi
linter=$(realpath "$linter")

if [ -z "$nixpkgs" ]; then
  echo "Fetching the nixpkgs pinned in flake.lock" >&2
  nixpkgs=$(flake eval --raw --impure --expr "
    let lock = builtins.fromJSON (builtins.readFile $repo/flake.lock);
    in (builtins.fetchTree lock.nodes.nixpkgs.locked).outPath
  ")
fi

if [ -n "$clone" ]; then
  for entry in "${repos[@]}"; do
    read -r name rev <<< "$entry"
    dir=$clone/${name/\//__}
    [ -d "$dir/.git" ] || git init -q "$dir"
    if [ "$(git -C "$dir" rev-parse -q --verify HEAD || true)" != "$rev" ]; then
      echo "Fetching $name" >&2
      git -C "$dir" fetch -q --depth 1 "https://github.com/$name" "$rev"
      git -C "$dir" checkout -q "$rev"
    fi
  done
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# Writes to $2 the hits of the files of the directory $1, sorted
lint_corpus() {
  local status=0
  (
    cd "$1"
    # Tracked files in a git checkout, every file elsewhere
    if [ -e .git ]; then
      git ls-files -z -- '*.nix'
    else
      find . -name '*.nix' -type f -print0
    fi \
      | LC_ALL=C sort -z \
      | xargs -0 --no-run-if-empty "$linter" lint
  ) > "$2.raw" 2> "$2.errors" || status=$?
  # xargs exits with 123 when the linter finds problems or cannot parse a file
  if { [ "$status" -ne 0 ] && [ "$status" -ne 123 ]; } \
    || grep -q 'panicked' "$2.errors"; then
    echo "The linter failed on $1 (exit $status):" >&2
    cat "$2.errors" >&2
    exit 1
  fi
  sed 's|^\./||' "$2.raw" | LC_ALL=C sort > "$2"
}

: > "$work/nixpkgs"
: > "$work/others"
: > "$work/materialized"

lint_corpus "$nixpkgs" "$work/nixpkgs"
echo "nixpkgs: $(git -C "$nixpkgs" rev-parse HEAD 2> /dev/null || echo "$nixpkgs")"
echo "files that do not parse: $(grep -c '^- ' "$work/nixpkgs.errors" || true)"

if [ -n "$others" ]; then
  # The other repositories are each a git checkout
  : > "$work/all"
  errors=0
  for dir in "$others"/*/; do
    name=$(basename "$dir")
    lint_corpus "$dir" "$work/one"
    sed "s|^|$name/|" "$work/one" >> "$work/all"
    errors=$((errors + $(grep -c '^- ' "$work/one.errors" || true)))
    echo "$name: $(git -C "$dir" rev-parse HEAD 2> /dev/null || echo unknown)"
  done
  LC_ALL=C sort "$work/all" \
    | awk -F: -v generated="$work/materialized" -v rest="$work/others" \
      '{ print > ($1 ~ /(^|\/)materialized\// ? generated : rest) }'
  echo "files of the other repositories that do not parse: $errors"
fi

# The hits of the rule $1 in the file $2
hits() {
  awk -F': ' -v rule="$1" '$2 == rule' "$2"
}

# $1 lines of stdin chosen at random with the seed, the same with every awk
pick() {
  awk -v wanted="$1" -v seed="$seed" '
    function next_random() {
      state = (state * 48271) % 2147483647
      return state
    }
    { line[NR] = $0 }
    END {
      state = seed % 2147483646 + 1
      for (i = 0; i < 10; i++) next_random()
      for (i = 1; i <= NR && i <= wanted; i++) {
        j = i + next_random() % (NR - i + 1)
        print line[j]
        line[j] = line[i]
      }
    }'
}

if [ -n "$only" ]; then
  rules=$only
else
  rules=$("$linter" lint --list-rules)
fi

printf '\n%-24s %8s %8s %13s\n' rule nixpkgs others materialized
for rule in $rules; do
  printf '%-24s %8d %8d %13d\n' "$rule" \
    "$(hits "$rule" "$work/nixpkgs" | wc -l)" \
    "$(hits "$rule" "$work/others" | wc -l)" \
    "$(hits "$rule" "$work/materialized" | wc -l)"
done

if [ "$sample" -gt 0 ]; then
  for rule in $rules; do
    for corpus in nixpkgs others; do
      printf '\n== %s, %s, seed %s\n' "$rule" "$corpus" "$seed"
      hits "$rule" "$work/$corpus" | pick "$sample"
    done
  done
fi
