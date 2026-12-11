# Research: security scanning (SAST) for Nix, and the parser choice

Date: 2026-12-11. Scope: research only. No product code changed.
Marks: **[verified]** = read in a repository or release file on this date.
**[unverified]** = from memory or a search summary. Check it before you rely on it.

## 1. Short answer

1. Alejandra already uses the newest rnix (0.15.1, released 2026-10-29) [verified].
   There is no newer API to move to. Stay on rnix.
2. Real SAST for Nix source is a gap in the ecosystem. Semgrep and Opengrep have no Nix
   language [verified for Semgrep]. A small `alejandra lint --security` rule set is possible
   on the rnix tree. The rules are syntactic. They find risky patterns. They do not prove a bug.
3. Build the security rules in a separate crate that uses the same rnix tree. Keep the
   formatter output rules untouched.

## 2. rnix: what Alejandra uses now

- `src/alejandra/Cargo.toml`: `rnix 0.15.1`, `rowan 0.17.0` [verified].
- Upstream: repository moved from `nix-community` to `NixOS` (`NixOS/rnix-parser`) in 0.15.1.
  Last commit 2026-10-28. Maintained again: 0.13.0 (2026-01-29), 0.14.0 (2026-02-16),
  0.15.0 (2026-10-22), 0.15.1 (2026-10-28) [verified in CHANGELOG.md].
- Changes since 0.12 that people call the "new API" [verified in CHANGELOG.md and MIGRATING.md]:
  - 0.13.0: path nodes split into `PATH_ABS`, `PATH_REL`, `PATH_HOME`, `PATH_SEARCH`.
    `foo//bar` is a syntax error. `parser` and `tokenizer` modules are private.
  - 0.14.0: `__curPos` has its own node kind.
  - 0.15.0: rowan 0.17. Minimum Rust 1.88, edition 2024.
- Alejandra compiles with 0.15.1, so it already handles these changes.

### Finding: declared Rust version is wrong
`src/alejandra/Cargo.toml` and `src/alejandra_wasm/Cargo.toml` say `rust-version = "1.78"`.
`src/alejandra_cli/Cargo.toml` says `1.85`. rnix 0.15.x needs 1.88 [verified].
Action: raise all three to 1.88 and say so in the changelog. This is a small fix.

### Error handling today
`format.rs` calls `rnix::Root::parse` and stops at the first error (`errors()[0]`) [verified].
rnix is error tolerant: it still returns a tree with error tokens. A linter can use that
tree to report many problems in one run.

## 3. Parser options for a formatter plus linter

| Option | Language | Trivia and comments | Error recovery | Fit |
|---|---|---|---|---|
| rnix 0.15.1 | Rust | Lossless tree (rowan). Comments and whitespace are tokens [verified] | Tolerant, one tree with error tokens [verified] | Best. Already used. |
| nixf / libnixf (nixd) | C++ | Lossless [unverified] | Designed for editors. Continues after errors, not fully equal to Nix on recovery [verified in its README] | Wrong language. LGPL-3.0 [verified]. |
| tree-sitter-nix 0.3.0 | C, bindings in Rust | Comments are "extras" nodes. Whitespace is not kept [unverified] | Good, incremental | Not lossless. Bad for a formatter. |
| tvix-eval parser | Rust | It uses rnix itself [unverified, not checked] | Same as rnix | No gain. |
| nixfmt-rs (hand-written parser) | Rust | Built for nixfmt layout [verified it exists] | Better messages by design | Small project. Not a library for lint rules. |

Recommendation: keep rnix. A move costs a full rewrite of 18 rule files (about 2,500 lines)
and 314 uses of `rnix::` [verified by grep]. The risk is formatting output changes for
nixpkgs. The gain is none that we need.

Open parser risks to watch: rnix is a small project with few maintainers.
Alejandra can vendor rnix if upstream stops. Tests that compare output on a nixpkgs sample
guard against a parser change.

## 4. SAST for Nix: what exists

| Tool | What it does | Source scan? | Notes |
|---|---|---|---|
| Semgrep | Pattern rules for many languages | No Nix language in `languages/` [verified]. Only `generic` mode works | Rule repo has `generic/secrets` rules that work on any text [verified] |
| Opengrep | Fork of Semgrep | Nix-specific rules: none found [unverified] | Packaged in Nix [search result] |
| statix | Lints and fixes anti-patterns | Yes. 18 lints, style only, no security [verified] | Uses rnix 0.12.0 [verified]. Last commit 2026-07-26 |
| deadnix | Unused bindings | Yes. Style only | Uses rowan 0.16 [verified]. Last commit 2026-10-03 |
| nixf-tidy (nixd) | Diagnostics: undefined variable, unused, duplicate attr, `with` misuse | Yes. No security rules [verified: list of `sema-*` kinds] | C++. Last commit 2026-12-06 |
| vulnix | CVE check of Nix store closures | No. It scans built derivations | Last commit 2026-10-26 [verified] |
| sbomnix + vulnxscan | SBOM and CVE scan | No. It scans built outputs | Last commit 2026-12-10 [verified] |

Conclusion: no tool scans Nix source for security patterns. This is a real gap and a
good point for the Alejandra brand.

## 5. Rules that a static scan can find

Easy (syntax only, on the rnix tree):

1. **Fetch without a hash.** `fetchurl`, `fetchzip`, `fetchFromGitHub` with no `hash`,
   `sha256`, or with a fake hash (`lib.fakeHash`, `"0000..."`, empty string).
2. **Impure builtin fetch.** `builtins.fetchurl`, `fetchTarball`, `fetchGit` with no
   `sha256` or `rev`. `builtins.currentSystem`, `builtins.getEnv`, `<nixpkgs>` search paths
   (impure, change by machine).
3. **Insecure transport.** `http://` URLs in fetchers. `--insecure`, `curl -k`, `wget --no-check-certificate`
   inside script strings.
4. **Unpinned flake inputs.** Input URL with no `rev`, or a branch name only, or
   `flake.lock` missing or `flake = false` inputs without a lock entry.
   (Needs the lock file: read JSON, not the Nix tree.)
5. **Secrets in source.** Use the Semgrep `generic/secrets` ideas: private key blocks,
   `AKIA...` keys, `password = "..."` in `.nix` files. Also `builtins.readFile` of a path
   that is a secret (puts it in the world-readable store).
6. **World-readable secrets in NixOS options.** `services.*.password = "..."`,
   `users.users.*.password`, `initialPassword`, `hashedPassword` is fine but `password` is not.
7. **Risky NixOS options.** `permitRootLogin = "yes"`, `PasswordAuthentication = true`,
   `networking.firewall.enable = false`, `security.sudo.wheelNeedsPassword = false`,
   `nixpkgs.config.permittedInsecurePackages`, `allowUnfree` (info only).
8. **setuid and capabilities.** `security.wrappers` with `setuid = true`, `owner = "root"`.
9. **Shell injection in derivations.** In `buildCommand`, `installPhase`, `shellHook`,
   or `writeShellScript` strings: `${...}` interpolation of a value into `eval`, `sh -c`,
   or `bash -c`; `curl ... | sh`; unquoted `${var}` in a command line; `rm -rf ${x}/`.
   The rule is a text scan of the string parts. Interpolation parts are visible in the tree.
10. **`builtins.exec`, `import-from-derivation`.** `import (pkgs.runCommand ...)` and
    `builtins.exec` run build output at evaluation time. Flag them.
11. **`mkDerivation` without `meta.license` or with `sha256 = ""`.** Supply chain hygiene.

Medium (needs scope or type knowledge): tracking a value from a `let` to a use; telling
`pkgs.fetchurl` from a local function with the same name; checking `with pkgs;` scopes.
Needs a small scope pass, like nixf's variable lookup.

Hard (needs evaluation): which package versions are vulnerable; whether a derivation is
reproducible; real data flow into a shell. These need `nix eval` or SBOM tools
(vulnix, sbomnix). Do not build them in Alejandra. Link to them in the docs.

## 6. Proposal: `alejandra lint --security`

- A new crate `alejandra_lint` on the same rnix tree. Not inside the formatter rules.
- Rule IDs `ALEJ-SEC-001`... with severity, a short message, a line and column, and a
  link to a docs page for each rule.
- Output: text, JSON, and SARIF (so GitHub code scanning can show it).
- Config in `alejandra.toml`: enable or disable a rule, path ignores, and an inline
  comment `# alejandra-ignore: ALEJ-SEC-003 reason`.
- Exit code non zero when a finding at or above a chosen severity exists.
- First slice (rules 1, 2, 3, 5, 6, 7, 10): about 7 rules, each 40 to 100 lines of Rust.
  Estimate: 1 to 2 weeks with tests and docs. Rule 4 needs a lock file reader: +2 days.
  Rule 9 needs a string scan with care for false positives: +1 week.
- Risk: false positives. Mark each rule "pattern", not "proof". Ship rules as warnings first.
- Tests: for each rule, one bad file, one good file, and a run on a nixpkgs sample to count noise.

## 7. Recommendation

1. Keep rnix 0.15.1. Fix the Rust version fields to 1.88.
2. Build `alejandra lint --security` with the first 7 rules. Brand: "the Nix formatter that also checks your code".
3. Do not add Semgrep. It has no Nix support. Offer a Semgrep `generic` config for secrets as an extra, if wanted.
4. Link vulnix and sbomnix in the docs for CVE scans of built outputs.
