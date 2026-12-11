# Architecture plan

This document says how the code is organized today, where it goes next,
and what is public API under semver.

## Today

| Crate | Role |
| --- | --- |
| `alejandra` (`src/alejandra`) | Library. Parses with `rnix`, applies the style rules, returns text. |
| `alejandra_cli` (`src/alejandra_cli`) | The `alejandra` command: file search, threads, messages, exit codes. |
| `alejandra_wasm` (`src/alejandra_wasm`) | Web build for the online playground. Not in the workspace build. |
| `alejandra_pre_commit` (root) | Wrapper package for the pre-commit hook. Not published. |

Inside `alejandra`: `format` (entry points), `config`, `version`
(public); `rules`, `parsers`, `builder`, `children`, `utils`
(private).

## Target

Goal: one shared parse step, so a future `alejandra lint` reuses it.

1. `alejandra_syntax` (new, small): parse, `Children`, positions, and
   the `Diagnostic` type (message, byte range, optional fix).
   Today this code is private in `alejandra`. It moves with no change
   in behavior.
2. `alejandra` (library): `format` rules on top of `alejandra_syntax`.
   Public API stays the same.
3. `alejandra_lint` (new, later): one rule per file, each rule is a
   function from syntax tree to `Vec<Diagnostic>`. No dependency on
   `alejandra` formatting rules. Rule list and research:
   `docs/linter-research.md` on branch `research-linter`.
4. `alejandra_cli`: subcommands. `alejandra [PATHS]` stays as it is
   (format). `alejandra lint [PATHS]` is added later. The existing
   syntax must keep working, so the subcommand needs a name no path can
   have, or an explicit `format` subcommand that is optional.
5. `alejandra_wasm`: unchanged. It may expose `lint` later.

Steps are small and each one keeps the output of the formatter
byte-identical (check with `scripts/check-nixpkgs.sh`).
Order: (a) this config change, (b) extract `alejandra_syntax`,
(c) add `lint` with the first rule, (d) telemetry and other features
each in their own change.

## Public API (semver)

Public, changes need a minor or major version:

- The style (formatting rules and the output for the default config).
- CLI: flags, environment variables, arguments, exit codes, stdout.
- Config file: file name, keys, values. All options are stable. None
  is "experimental".
- Rust API of `alejandra` (`format`, `config`, `version`).

A new config option may be added in a minor version; its default must
keep the old output. Changing a default is a major version.

Deprecation: an item is marked deprecated in the changelog and keeps
working for at least one major version. Example: `--experimental-config`
is a deprecated alias of `--config` (5.1).

## Open choices (asked on the admin task)

- Mark `Config` and `Indentation` as `#[non_exhaustive]` so new options
  are not breaking for library users. This is a breaking change once
  (6.0.0) and makes later changes safe.
- Version of this release: 5.1.0 (additive, with the deprecated alias).
