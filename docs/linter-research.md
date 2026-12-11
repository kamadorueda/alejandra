# Alejandra as a linter: research

Date: 2026-12-11. Status: research only. No code changed.

Question: should Alejandra also be a linter?
What other static analysis fits Alejandra?

## Short answer

Yes, in a small and safe form.
Add a separate `alejandra lint` command with a few rules.
Each rule must flag a real issue at least 95% of the time (Kevin's rule, see
"Quality rule").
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

This is the full list of what is possible. Only the rules in the table of
"Quality rule" ship. Many rules below are cut by the 95% rule.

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

## Quality rule: at least 95% confidence (Kevin, 2026-12-11)

Kevin's rule: a rule ships only if it flags a real issue at least 95% of the time.
Fewer rules that add value are better than many rules that add noise.

A "real issue" means: a maintainer of the code would accept the fix.
A style opinion is not a real issue.

### How we measure

1. Run the rule on a large corpus: nixpkgs master, the NixOS modules,
   and 20 popular flake repositories.
2. Collect every hit. If there are more than 200 hits, take a random sample of 200.
3. Label each hit by hand as "real issue" or "false positive".
4. Ship the rule only if at most 2 of 200 hits are false positives.
   (This gives a 95% statistical lower bound of about 95%.)
   With fewer than 200 hits, a rule ships only if all hits are real.
5. Two rules have free ground truth. Nixpkgs evaluates, so "undefined variable"
   and "duplicate attribute" must give zero hits on valid nixpkgs files.
   Any hit there is a false positive.
6. Keep the corpus run in CI as a regression test. A new false positive blocks the release.
7. Autofix is a second gate. After a fix, parse again. The fix must keep the tree
   equal except for the planned change.

The confidence numbers below are my estimates before any measurement.
They only choose what to try first. The measurement decides.

### Rules: decision for each

| Rule | Estimate | Decision | Why |
|---|---|---|---|
| unused-let-binding (also unused inherit name) | 99% | Ship candidate | Lexical scope is exact. A name that nothing reads is dead code. Skip names that start with `_`. |
| unused-lambda-argument and pattern name | 96% | Ship candidate, measure first | Real dead code. Risk: a module argument kept on purpose for documentation. Skip `_` names and the `...` pattern. |
| undefined-variable | 98% | Ship candidate | Inside a `with`, the name may come from the `with`, so skip. Risk: the built-in names list. Zero hits on nixpkgs is the test. |
| duplicate-attribute | 99% | Ship candidate | Nix refuses it, except for two nested sets (`a.b = 1; a.c = 2;`) which merge. The rule must model that. |
| empty-let-in (`let in x`) | 99% | Ship candidate | Never intended. Rare. |
| empty-inherit (`inherit;`) | 99% | Ship candidate | Never intended. Rare. |
| unquoted-uri (`http://x` without quotes) | 97% | Ship candidate | Deprecated syntax. Needs the corpus to check false parses. |
| legacy-let (`let { body = ...; }`) | 99% | Ship candidate | Deprecated syntax. Rare. |
| deprecated-to-path (`builtins.toPath`) | 99% | Ship candidate | Deprecated builtin. Rare. |
| unused-with | 90% | Measure first, probably cut | A `with` is unused only if the body has no free names. Easy to get wrong with builtins. |
| unused-rec | 90% | Measure first, probably cut | Many people keep `rec` for the next edit. |
| bool-comparison (`x == true`) | 90% | Cut | `x == true` and `x` differ when `x` is not a bool. The fix is not safe. |
| manual-inherit (`a = a;`) | 95% real, low value | Cut | A style opinion. Nobody asked for the fix. |
| useless-parens | 90% | Cut | Parentheses are often kept on purpose for reading. Pure noise risk. |
| eta-reduction (`x: f x`) | 80% | Cut | It changes strictness and error messages. |
| collapsible-let-in | 80% | Cut | Style only. |
| shadowing, `with` hides names | 70% | Cut | An opinion, many hits. |
| Tier C and all nixpkgs rules | n/a | Not now | Kevin: no nixpkgs specifics for now. |

Result: 9 ship candidates, and 2 more that need a measurement.
Most hits will come from the three unused-name rules.
The other rules are rare, but each hit is almost always right.

A rule that fails the measurement is deleted, not kept behind a flag.
No severity levels and no configuration. A pragma `# alejandra: ignore <rule>`
is the only knob.

## Options

### A. Stay a formatter

- Work: none.
- Risk: none.
- Gain: none. Improve only parse error messages (Tier E), about 1 to 2 days.

### B. Small separate linter (recommended)

Scope:

- New crate `alejandra_lint` and a new command `alejandra lint`.
  The formatter crate and its semver stay unchanged.
- Scope analysis engine, and the 9 ship candidates of the table in "Quality rule".
  Tier lists above show what is possible. The table shows what ships.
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
| 9 rules with fixes, 0.3 each | 2.5 |
| CLI, JSON and GitHub output, pragma | 1.5 |
| Corpus run, labeling 200 hits per rule, CI regression test, fix keeps a parse | 3 |
| Docs, playground, VS Code and pre-commit hook updates | 1.5 |
| Total | 12 to 13 |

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

1. Step 1 (3 days): scope engine, 3 rules (unused binding, undefined variable,
   empty let-in), `alejandra lint` with text output. Run on nixpkgs.
   Show Kevin the false positive count.
2. Step 2 (9 to 10 days): the other rules, fixes, JSON and GitHub output, playground.

Stop after step 1 if the nixpkgs corpus shows more than 2 false positives in 200 hits per rule.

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
