# Architecture plan

This document says how the code is organized today, where it goes next,
and what is public API under semver.

## Today

| Crate | Role |
| --- | --- |
| `alejandra` (`src/alejandra`) | Library. Parses with `rnix`, applies the style rules, returns text. |
| `alejandra_cli` (`src/alejandra_cli`) | The `alejandra` command: file search, threads, messages, exit codes. |
| `alejandra_lint` (`src/alejandra_lint`) | Library. Parses with `rnix`, runs the lint rules, returns diagnostics and fixes. |
| `alejandra_wasm` (`src/alejandra_wasm`) | Web build for the online playground. It has `format`, `lint` and `lint_fix`. Not in the workspace build. |
| `alejandra_pre_commit` (root) | Wrapper package for the pre-commit hook. Not published. |

Inside `alejandra`: `format` (entry points), `config`, `version`
(public); `rules`, `parsers`, `builder`, `children`, `utils`
(private).

## Target

`alejandra_lint` and `alejandra lint` exist. The formatter and the linter
parse with `rnix` on their own. They share no code.

A shared crate for the parse step (positions, `Children`, `Diagnostic`)
is not planned for now. Add one only if both crates need the same code.

Each change keeps the output of the formatter byte-identical
(check with `scripts/check-nixpkgs.sh`).

## Layout of `alejandra_cli`

One concern per file. Files that only describe or compute things
(`args.rs`: every option of every command; `verbosity.rs`; `ads`) are kept
apart from files that do I/O (`fmt.rs`, `lint.rs`, `check.rs`, `lsp.rs`:
files, threads, stdout, exit codes). `cli.rs` only parses the command line
with clap and runs the command; there is no manual argument parsing.
Tests live in `tests/`, not inline. CLI tests are fixtures in
`tests/inputs*` plus golden output (`output*.txt`, update with `UPDATE=1`).

The `lsp/` directory follows the same split. Pure files only compute JSON
from text (`position.rs`: UTF-16 positions; `diagnostics.rs`;
`code_actions.rs`; `formatting.rs`; `messages.rs`: the JSON-RPC messages).
The files that do I/O or keep state are `transport.rs` (the
`Content-Length` framing) and `server.rs` (the open documents and the
dispatch of requests). The LSP tests send the messages in
`tests/inputs_lsp/*.json` to the real server and compare its answers with
`tests/output_lsp.txt`.

## Layout of `alejandra_lint`

Same rules as the formatter. `src/rules/` has one file per rule
(`unused_binding.rs`, `empty_let_in.rs`, ...), or one file per group of
rules that read the same thing (the `fetch_*` rules read a call with
`fetchers.rs`). A rule is a pure function: it takes the syntax tree (and
the source, and the scope analysis) and returns `Vec<Diagnostic>`; it does
not read files or keep state. What rules share lives in its own file:
`comments.rs`, `edits.rs` (edits that remove code), `report.rs`.
`rules/mod.rs` only has the list of rules (`RULES`) and `run`, which calls
them. `scope.rs`, `globals.rs` (the names that Nix defines), `pragma.rs` and `fix.rs` are pure too and stay apart from
the rules.

Tests live in `tests/`, not in the code, and are table-driven like the
formatter's (`tests/cases.rs` runs the fixtures). A case is the folder
`tests/cases/<rule>/<case>/` with `in.nix`, `problems.txt` (one diagnostic
per line, `line:column: rule: message`, empty if there are none), and
`out.nix` only when `fix` changes the code (`error.txt` instead, for code
that does not parse). The runner also checks that every fix keeps the code
valid and is stable. To add a test, add a folder and run `UPDATE=1 cargo
test`. `tests/negative.rs` has code that a rule must not report.
`tests/docs.rs` checks that `LINT.md`, the fixtures and
`scripts/check-lint-nixpkgs.sh` list every rule.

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

## Decisions

- `Config` and `Indentation` become `#[non_exhaustive]` in 6.0.0, which
  ships together with the linter (Kevin, admin #2535). Until then, 5.x
  keeps them as they are.
- The config change ships as 5.1.0 (additive, with the deprecated alias).
