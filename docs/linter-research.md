# Alejandra as a linter: research

Date: 2026-12-11. Status: research only. No code changed.

Question: should Alejandra also be a linter?
What other static analysis fits Alejandra?

## Short answer

Yes, in a small and safe form.
Add a separate `alejandra lint` command with about 10 rules.
Keep the formatter unchanged.
Do not copy the whole of statix, deadnix and nixpkgs-lint.

Recommended choice: option B below.

## What Alejandra has today

- Alejandra parses with `rnix` 0.15.1 and `rowan`.
  `rnix` gives a lossless syntax tree: it keeps comments and spaces.
- The formatter has one rule file per node kind (`src/alejandra/src/rules/*.rs`).
  The rules decide layout. They do not decide meaning.
- Alejandra has no scope analysis.
  It does not know which name a variable refers to.
  A linter needs this for unused code.
- Alejandra already reports parse errors with line and column
  (`src/alejandra/src/format.rs`).
- Alejandra has a CLI with `--check`, parallel file search and
  `.gitignore` support. A lint command can reuse all of it.
- Alejandra has a WebAssembly build for the online playground.
  Lint results could show there at low cost.
- Alejandra is under the Unlicense and has no configuration by design.
  Changes to the default style are a major version (README, Versioning).

## What exists today

| Tool | What it does | Language, parser | State |
|---|---|---|---|
| statix | 15 lints and `statix fix`. Names: bool_comparison, empty_let_in, manual_inherit, manual_inherit_from, legacy_let_syntax, collapsible_let_in, eta_reduction, useless_parens, empty_pattern, redundant_pattern_bind, unquoted_uri, empty_inherit, deprecated_to_path, bool_simplification, useless_has_attr | Rust, `rnix` | MIT. The README says it moved to tangled.org. The last commit is about one year old and there is no release or tag. Nixpkgs packages a fork from Molybdenum Software. |
| deadnix | Unused let bindings, lambda arguments, pattern names and inherit names. `--edit` removes them. `# deadnix: skip` pragma. | Rust, `rnix` | GPL-3.0. Release date not checked. |
| nixf-tidy (nixd project) | Better parse errors, unused code (arguments, variables, `rec`, `with`), `with` that hides names | C++ | Used in a nixpkgs CI workflow since 2024. New rules are added in C++. |
| nil | Language server. It also reports diagnostics. | Rust | Its diagnostics page was not readable (HTTP 404). Not checked. |
| nixd | Language server. Uses libnixf. | C++ | Active. A July 2026 proposal (nixd issue 866) adds rules for NixOS option definitions: priorities, redundant `mkForce`, `mkIf` problems. |
| nixpkgs-lint | Nixpkgs-specific checks | tree-sitter | Not checked in detail. |

Facts that matter for the decision:

1. The two Rust tools (statix, deadnix) use the same parser as Alejandra.
2. statix development looks stalled.
   Nixpkgs already depends on a fork.
   deadnix is GPL, so nobody can copy its code into an Unlicense project.
3. Nixpkgs CI picked a C++ tool (nixf-tidy) for its lint check.
   A new Rust tool would need to win people by speed and low false positives.
4. No tool in the Nix world combines a formatter and a linter in one binary.
   Rust (rustfmt and clippy) and Python (ruff) users like this.

Not verified: the exact lint codes of statix, the diagnostics list of nil,
and the release date of deadnix. Check them before copying any names.

## What static analysis fits Alejandra

Tier A. Syntax only, no scope needed. Safe to fix automatically.

- Useless parentheses: `(foo)` as an attribute value or list item.
- Empty `let ... in`: `let in x`.
- Collapsible `let a = 1; in let b = 2; in x`.
- Empty `inherit;`.
- Empty pattern `{ ... }:`: use `_:`.
- Pattern bind that is not needed: `{ a }@x:` when `x` is unused (needs scope).
- Boolean comparison: `x == true`.
- Manual inherit: `a = a;` becomes `inherit a;`.
- Unquoted URL: `http://x` becomes a quoted string. Nix deprecates it.
- Legacy `let { body = ...; }` syntax.
- `builtins.toPath` and other deprecated names that have a clean replacement.
- Duplicate keys in one attribute set (`{ a = 1; a = 2; }` is an error in Nix).

Tier B. Needs scope analysis. This is the main new engine.

- Unused let binding, lambda argument, pattern name and inherit name.
- Unused `rec`. Unused `with`.
- Undefined variable (needs the list of builtins and a flag for `with`).
- Shadowed names (warning only).
- A `with` that hides names. It is a known source of bugs.
- Eta reduction: `x: f x` becomes `f`. Needs scope to be safe.

Tier C. Nixpkgs-specific. High maintenance.

- `rec` in `mkDerivation`: use `finalAttrs`.
- `with lib;` in `meta`.
- Removed or renamed functions (`lib.mdDoc`), `sha256` instead of `hash`.
- Option definition rules (the nixd proposal).

These rules change with nixpkgs every month.
Nixpkgs-lint and nixf already cover part of them.
Alejandra should not start here.

Tier D. Needs evaluation. Out of scope.

- Type errors, infinite recursion, missing attributes.
  This needs a Nix evaluator (Nix itself, or tvix).
  Alejandra stays a parser tool.

Tier E. Formatter-adjacent. Cheap and in the spirit of Alejandra.

- Better parse error messages (missing `;`, stray character at end of line).
- "This file would change" is the existing `--check`.
- Report a comment that the formatter cannot keep in place.

## Options

### A. Stay a formatter

- Work: none.
- Risk: none.
- Gain: none. Improve only parse error messages (Tier E), about 1 to 2 days.

### B. Small separate linter (recommended)

Scope:

- New crate `alejandra_lint` and a new command `alejandra lint`.
  The formatter crate and its semver stay unchanged.
- Scope analysis engine (Tier B), about 10 rules from Tier A and Tier B.
- No configuration, as for the formatter. Allow one line pragma
  `# alejandra: ignore <rule>` to silence a rule.
- Output: human text, JSON, and the GitHub Actions error format.
- `--fix` only for rules that keep meaning. After each fix, parse again.
  Refuse a fix that does not parse or that changes the tree in a way
  that the rule did not plan.
- Show the lint results in the online playground (WebAssembly).
- Rules are written from the Nix language manual, not by copying
  statix (MIT notice problem) or deadnix (GPL).

Effort (agent days, one agent at a time):

| Part | Days |
|---|---|
| Scope analysis engine and tests | 3 to 4 |
| 10 rules with fixes, 0.3 each | 3 |
| CLI, JSON and GitHub output, pragma | 1.5 |
| Corpus test on all of nixpkgs: no false positive, no crash, fix keeps a parse | 2 |
| Docs, playground, VS Code and pre-commit hook updates | 1.5 |
| Total | 11 to 12 |

Risks:

- False positives. They destroy trust fast.
  Mitigation: run on all nixpkgs, review every hit class, start with few rules.
- A wrong autofix breaks code.
  Mitigation: fix only Tier A and unused-binding removal. Re-parse after fix.
  Compare with `nix-instantiate --parse` in tests.
- Brand: "The Uncompromising Nix Code Formatter" becomes broader.
  Mitigation: separate command and crate, README section, formatter unchanged.
- Maintenance for every new Nix syntax change in `rnix`.
- Binary size: Kevin wants small binaries (stripped 3.07 MB in 5.0.0).
  The linter shares `rnix`, so it adds little. Measure it. A Cargo feature can remove it.
- Release: crates.io publish is deferred by Kevin. The crate can stay unpublished.

### C. Full linter

All of statix, deadnix, and some nixpkgs rules (Tier A, B, C).

- Effort: 25 days or more, and constant work after.
- Risk: high. Overlaps with nixf-tidy and nixpkgs-lint.
  Nixpkgs rules go out of date.
- Not recommended now.
  Decide again after B ships and people use it.

## Recommended choice

Option B, in two steps:

1. Step 1 (3 days): scope engine, 3 rules (unused binding, useless parentheses,
   empty let-in), `alejandra lint` with text output. Run on nixpkgs.
   Show Kevin the false positive count.
2. Step 2 (8 days): the other rules, fixes, JSON and GitHub output, playground.

Stop after step 1 if the nixpkgs corpus shows too many false positives.

## Questions for Kevin

1. Go with option B? Or stay a formatter (A)?
2. Should the linter be in the same binary (`alejandra lint`), or a new binary?
   Recommended: same binary, separate crate, Cargo feature on by default.
3. Is a lint rule with a fix allowed to run on `alejandra` without a flag?
   Recommended: no. Fixes only with `alejandra lint --fix`.

## Sources

- statix: https://tangled.org/oppi.li/statix and https://raw.githubusercontent.com/oppiliappan/statix/master/readme.md
- deadnix: https://github.com/astro/deadnix
- nixf-tidy in nixpkgs CI: https://discourse.nixos.org/t/we-added-a-linter-to-nixpkgs-checking-workflows/49722
- nixd libnixf: https://github.com/nix-community/nixd/tree/main/libnixf
- Nix option lint proposal: https://discourse.nixos.org/t/nix-lint-option-definition-diagnostics-static-analysis-rules/79181
- List of Nix linters: https://discourse.nixos.org/t/list-of-nix-linters/19279
