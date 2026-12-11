# Security scanning (SAST) for Nix and the new rnix API

Date: 2026-12-11. Status: research only. No code changed.
Related: `docs/linter-research.md` on branch `research-linter`.

Two questions:

1. Can Alejandra add SAST (static security scanning)?
2. Is the new rnix API better for this use case?

## Short answer

1. Yes, but only as a small group of "security" rules inside the planned
   `alejandra lint`. About 8 rules, 3 to 4 agent days.
   Do not build CVE scanning or taint analysis. Other tools do CVE scanning.
2. Alejandra already uses the newest rnix (0.15.1).
   No migration is needed. The new API is a small gain for a linter:
   use the typed `rnix::ast` layer for the linter, keep the formatter as is.
   One real problem: the declared minimum Rust version is too low.

## Part 1. SAST for Nix

### What exists

- No Nix-specific SAST ruleset was found.
  Searches found general tools only (Semgrep rule packs, Opengrep).
  Not verified: whether Semgrep or Opengrep parse Nix.
- Secret scanners (gitleaks, trufflehog) read any text file, so they work on `.nix` files.
  They know nothing about Nix.
- `vulnix` and `sbomnix` look for known CVEs in built derivations.
  They need an evaluated or built closure. A parser cannot do this.
  Not checked in this research: their current state.
- Real Nix security events are about fetchers and the store.
  Example: [CVE-2024-47174](https://discourse.nixos.org/t/security-advisory-unsafe-handling-of-credentials-in-pkgs-fetchurl/52767)
  (the builtin `<nix/fetchurl.nix>` skipped TLS checks).
  A source scanner can find the use of the old fetcher.

### What a parser-only scanner can find

Alejandra reads syntax. It does not evaluate Nix.
So it can find patterns, not values.
These rules have a clear text pattern and a low false positive rate.

Tier S1. High precision. Recommended.

| Rule | Finds | Why it matters |
|---|---|---|
| `fetch-no-hash` | `fetchurl`, `fetchzip`, `fetchFromGitHub`, `fetchTarball` with `lib.fakeHash`, an empty hash (`sha256 = ""`), or no hash at all | The download is not pinned. A changed upstream file changes the build. |
| `fetch-insecure-url` | `http://` (not `https://`) in a fetcher `url` | No TLS: a network attacker can change the file. The hash helps, but the first fetch is blind. |
| `fetch-mutable-ref` | `builtins.fetchGit`/`fetchTarball` without `rev` or hash, or `ref = "main"`/`"master"` | Not reproducible. Supply chain risk. |
| `old-builtin-fetchurl` | `import <nix/fetchurl.nix>`, `builtin:fetchurl` | The CVE-2024-47174 pattern. |
| `secret-literal` | String literals that match known secret formats (private key header, AWS key id, GitHub token prefix) or options named `password`, `token`, `secret`, `apiKey` set to a non-empty literal | Everything in a Nix string goes to `/nix/store`. The store is readable by every local user. |
| `secret-path-copy` | A path literal that is a likely secret file (`./secrets.json`, `./id_rsa`) used in a config | A path literal is copied into the store. The secret becomes public to local users. |
| `sandbox-off` | `__noChroot = true`, `sandbox = false` | A build can read the host and the network. |
| `unsafe-exec` | `builtins.exec` | It runs a program during evaluation. |

Tier S2. NixOS configuration risks. Useful, but each one is an opinion.
Allow the user to silence each rule with a pragma.

- `services.openssh.settings.PermitRootLogin = "yes"`, `PasswordAuthentication = true`.
- `networking.firewall.enable = false`.
- `security.sudo.wheelNeedsPassword = false`.
- `nix.settings.trusted-users` contains `"*"`, or `allowed-users` is `*`.
- `nixpkgs.config.permittedInsecurePackages`, blanket `allowUnfree` or `allowInsecure`.
- `users.users.<name>.initialPassword` or `password` set to a literal.

Tier S3. Heuristic. High false positive risk. Not recommended in step 1.

- Shell injection: `${x}` inside `writeShellScript` or `runCommand`
  without `lib.escapeShellArg`. The parser cannot know if `x` is trusted.
- Impure inputs: `builtins.currentSystem`, `<nixpkgs>` search paths.
- Flake input checks (`flake.lock`): other tools do this better.

Tier S4. Not possible with a parser. Out of scope.

- CVE matching (needs the derivation graph; use vulnix or sbomnix).
- Data flow or taint analysis (needs evaluation).
- Checking that a hash is correct.

### Fit with Alejandra

- The planned `alejandra lint` (task #2534) already needs a scope engine and a rule API.
  Security rules are more rules of the same kind. They add little code.
- Tier S1 and S2 rules are "no nixpkgs specifics" friendly:
  they use names from the Nix language and from NixOS options, not from nixpkgs package internals.
  Kevin said "no nixpkgs specifics for now" on #2534. The fetcher names
  (`fetchurl`, `fetchFromGitHub`) are nixpkgs functions.
  Ask Kevin if they are allowed (see questions).
- Output: add SARIF output. GitHub code scanning shows SARIF as security alerts.
  This is the standard way to ship SAST results. Effort: about 1 day.
- Risk: a security tool with false positives loses trust fast.
  A missed finding gives false comfort. The docs must say plainly:
  "Alejandra lint finds patterns. It is not a full security audit."
- The README promise "uncompromising formatter" stays true for `alejandra`.
  Security rules live only in `alejandra lint`.

### Effort

| Part | Agent days |
|---|---|
| Tier S1, 8 rules, tests | 2 |
| Tier S2, about 6 rules | 1 |
| SARIF output | 1 |
| Corpus run on nixpkgs and NixOS modules, tune false positives | 1 |
| Docs | 0.5 |
| Total, after the lint engine exists | 4 to 5 |

## Part 2. Is the new rnix API better?

### Facts (checked 2026-12-11)

- crates.io: latest rnix is 0.15.1 (2026-10-29). Alejandra uses 0.15.1.
- Releases: 0.12.0 (2025-01), 0.13.0 (2026-01), 0.14.0 (2026-02), 0.15.0 (2026-10), 0.15.1 (2026-10).
  So 0.12 to 0.15 are all new in the last two years. After 0.11 (2022) the crate was quiet for 2 years.
- The repository moved from `nix-community` to `NixOS`
  ([rnix-parser](https://github.com/NixOS/rnix-parser)).
- What changed ([CHANGELOG](https://github.com/NixOS/rnix-parser/blob/master/CHANGELOG.md)):
  - 0.13: path types are separate kinds (`NODE_PATH_ABS`, `_REL`, `_HOME`, `_SEARCH`).
    A `foo//bar` path is now a syntax error. The `parser` and `tokenizer` modules are private
    (use `Root::parse` and `tokenize`).
  - 0.14: `__curPos` is its own node. Fix for `/${` paths.
  - 0.15: rowan 0.17, minimum Rust 1.88, edition 2024, faster tokenizer,
    a parse fix for empty dynamic attribute selects (`{}.${}`).
- Alejandra already handles the new kinds (`NODE_PATH_*`, `NODE_CUR_POS` in `builder.rs`).
- Alejandra uses only the raw syntax tree (`SyntaxKind`, `SyntaxNode`).
  It does not use the typed `rnix::ast` layer at all (no `ast::` use in `src/`).

### Is it better for a linter?

Yes, a little, for three reasons:

1. Distinct path kinds help rules such as `secret-path-copy` and relative path checks.
   Before 0.13 the rule had to read the text.
2. Fewer false parses. The `{}.${}` fix and the `/${` fix mean fewer wrong trees.
3. The typed `ast` layer (`Expr` enum, typed nodes) makes rules shorter and safer than
   matching raw `SyntaxKind`. The formatter does not need it. The linter would.

Not better:

- There is no semantic layer in rnix: no scopes, no name resolution.
  The scope engine of the linter must be written in Alejandra either way.
- rnix has no lint or diagnostic API. Parse errors are plain errors.

Other parsers (not checked in depth): `nixf` (C++, used by nixd), `tree-sitter-nix`
(used by nixpkgs-lint), `nixel` (Rust, a different design).
rnix is the right fit: it is Rust, lossless, used by statix and deadnix,
and Alejandra has no reason to leave it.

### Problems found

1. **Declared Rust version is wrong.**
   `src/alejandra/Cargo.toml` says `rust-version = "1.78"`.
   `src/alejandra_wasm/Cargo.toml` says `1.78`. `src/alejandra_cli/Cargo.toml` says `1.85`.
   rnix 0.15.1 declares `1.88`. A user on Rust 1.78 to 1.87 gets a build error
   from rnix, not a clear message from Alejandra.
   Fix: set all three to `1.88`, or pin rnix to 0.14 if old Rust matters.
   Not tested here: no Rust build was run for this research.
2. **Upgrade cost.** Three of the last four rnix releases are breaking.
   Each one needs a change in the formatter and can change the output on edge cases.
   Policy suggestion: pin an exact version (`=0.15.1`) and upgrade on purpose,
   with the formatter tests and a nixpkgs diff run.
3. **Output risk.** A parser change can change the formatting of some files.
   Alejandra's rule is that a default-style change is a major version.
   Check every rnix bump with the nixpkgs sample diff.

## Recommendations and questions

1. Add the Tier S1 and S2 security rules to `alejandra lint`
   after the step 1 (scope engine) is done. SARIF output included.
2. Do not build CVE scanning. Link to vulnix and sbomnix in the docs.
3. Keep rnix 0.15.1. Pin it exactly. Fix the declared Rust version (a small separate change).
4. Use `rnix::ast` in the linter. Keep the formatter on the raw tree.

Questions for Kevin (also on admin task #2536):

- Q1. Add the security rules (S1, S2, SARIF) to the planned linter?
  Recommended: yes, after lint step 1.
- Q2. Are fetcher rules allowed? They use nixpkgs function names, and #2534 said
  "no nixpkgs specifics for now". Recommended: yes. They are the main Nix supply chain risk.
- Q3. Fix the Rust version in the three `Cargo.toml` files to 1.88 now?
  Recommended: yes (small change, its own branch).

## Sources

- rnix changelog: https://github.com/NixOS/rnix-parser/blob/master/CHANGELOG.md
- rnix migration guide: https://github.com/NixOS/rnix-parser/blob/master/MIGRATING.md
- crates.io rnix: https://crates.io/crates/rnix
- CVE-2024-47174 advisory: https://discourse.nixos.org/t/security-advisory-unsafe-handling-of-credentials-in-pkgs-fetchurl/52767
- Semgrep registry (no Nix ruleset found): https://registry.semgrep.dev/rule
