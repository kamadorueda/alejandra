# Alejandra branding proposal

Date: 2026-12-11. Status: proposal only. No public text changed.

Context: Alejandra grows from a formatter into a formatter, a linter and
a static analyzer for Nix (see `docs/linter-research.md`). The plan also
adds opt-out usage telemetry, makes the experimental options part of the
stable API, and may add security scanning. This document proposes how to
present all of this.

## 1. How other tools present themselves

| Tool | Positioning line | What we learn |
|---|---|---|
| ruff | "An extremely fast Python linter and code formatter, written in Rust." | One sentence. Speed first. Both jobs in one line. Command names are `ruff check` and `ruff format`. |
| biome | "Format, lint, and more in a fraction of a second." (from memory; check before use) | The word "more" leaves room to grow. One toolchain. Commands `biome format`, `biome lint`, `biome check`. |
| statix | "Lints and suggestions for the Nix programming language." | Plain. Commands `statix check`, `statix fix`. Shows one example in the README. |
| deadnix | "Scan `.nix` files for dead code (unused variable bindings)." | Names one narrow job. No brand voice. |
| nixfmt | "The official formatter for Nix language code." | Authority claim. One job. |

Gaps we can use:

1. No Nix tool does format and lint in one binary. ruff and biome show that
   users like this.
2. Nix tools say what they do, not why you should trust them. Alejandra
   already has a voice ("Uncompromising", "Transparent", "Reliable").
3. Nobody in Nix gives a clear stability promise. Alejandra has semver and
   can say it in one line.

## 2. Command naming

Keep the bare command working: `alejandra .` formats, as today.
Do not break existing editor and pre-commit setups.

| Command | Job | Notes |
|---|---|---|
| `alejandra fmt` (alias: `alejandra .`) | Format files. | `alejandra .` stays for compatibility and stays the main example. |
| `alejandra lint` | Report lint findings. | `--fix` applies safe fixes only. |
| `alejandra check` | Run `fmt --check` and `lint` together. Exit code 1 on any finding. | The one line for CI. Same idea as `biome check`. |

Recommendation: these three names. They are short, they are the verbs that
ruff, biome and rustfmt/clippy users already know, and `check` gives one
CI line. Avoid `analyze` and `scan` as command names; use them in prose only.

## 3. Brand options

### Option A. "Format, lint, check" (recommended)

- Positioning line: **Alejandra: format, lint and check your Nix code.**
- Tagline: **The Uncompromising Nix Toolkit.** (keeps "Uncompromising")
- GitHub description (350 character limit, this is 86):
  "Format, lint and check Nix code. Fast, uncompromising, written in Rust."
- Why: it keeps the old name for the formatter ("The Uncompromising Nix
  Code Formatter" becomes "...Nix Toolkit"), so old users recognize it. It
  says the three jobs in plain words.
- Risk: "Toolkit" is a bit vague. Mitigation: the first line is concrete.

### Option B. "The Nix quality tool" (ruff style)

- Positioning line: **An extremely fast Nix formatter and linter, written in Rust.**
- Tagline: **Fast, uncompromising Nix.**
- GitHub description: "An extremely fast Nix formatter and linter, written in Rust."
- Why: copies the best known pattern. Clear on day one.
- Risk: "extremely fast" is a claim we must prove with numbers on every
  release (nixpkgs in about 14 s on 4 threads today; lint speed is not
  measured yet). It also sounds like ruff, so less distinct.

### Option C. "Keep the formatter brand, add the linter below it"

- Positioning line: **The Uncompromising Nix Code Formatter. Now it also lints.**
- Tagline: unchanged.
- GitHub description: "The Uncompromising Nix Code Formatter, with a built-in linter."
- Why: lowest risk. No identity change. Good if the linter stays small
  (about 10 rules, option B of the research).
- Risk: the linter looks like a side feature. Harder to grow into static
  analysis and security scanning later. Needs a second rebrand then.

### Recommendation

Option A. It is honest about the new scope, keeps the "Uncompromising"
identity, and has room for SAST rules later without a second rebrand. If
Kevin wants the smallest change, take option C and revisit when the linter
has more than 20 rules.

## 4. README structure (for option A)

1. Title and one-line positioning. Badges as today.
2. A 3-line terminal example: `alejandra .`, `alejandra lint`, `alejandra check`.
3. "Why Alejandra": four short points: Fast, Reliable, Beautiful,
   Transparent (kept), plus one new: **Safe fixes** ("every autofix keeps
   your code meaning and is re-parsed before writing").
4. Three sections, one per command: Format, Lint, Check. Each has one
   example and a link to the full docs (`STYLE.md` for format, a new
   `LINTS.md` for rules).
5. Getting started (as today).
6. Stability and versioning (see section 7).
7. Telemetry (see section 6).
8. Integrations, alternatives, contributors, footnotes (as today). In
   "Alternatives", name statix, deadnix, nixfmt and nixpkgs-fmt with
   neutral words; say what Alejandra does differently.

## 5. Project metadata

- Repository description: see the chosen option above.
- Topics: `nix`, `nixos`, `formatter`, `linter`, `static-analysis`, `rust`,
  `code-style`, `nix-flake`, `sast` (add `sast` only when security rules
  ship). Remove none of the old topics.
- Cargo `description` in the three crates: same text as the repository
  description.
- Website (alejandra.kamadorueda.com) hero copy for option A:
  - Heading: "Format, lint and check your Nix code."
  - Sub: "One fast binary. Same code, same meaning, every time."
  - Three cards: Format ("Uncompromising style, no options to argue
    about"), Lint ("Find unused code and common mistakes. Fix the safe
    ones for you."), Check ("One command for CI. Exit 1 when something is
    wrong.").
  - Playground: add a "Lint" tab beside the format output.
  - Footer: link to the telemetry and stability sections. Note: this site
    is on kamadorueda.com, so it must not show the Utilarium app footer.
- Apps copy rule: where the site or README names our apps, write "X by
  Utilarium".

## 6. How to describe telemetry

Facts to state (they must match the code that ships):

- Alejandra sends one anonymous "job done" event when a format or lint run
  ends. It is on by default and the user can switch it off with an
  environment variable.
- It never sends file names, paths, file content, code, user names or
  host names.
- It fails silently and fast: no Internet, a down server or a slow
  response never changes the exit code or the output, and it never delays
  the command by more than a short timeout.

Proposed text for the README (short, plain, honest):

> ### Telemetry
>
> Alejandra counts how often it runs. After a format or lint run, it sends
> one anonymous event: the command, the Alejandra version, the operating
> system, the CPU architecture, the number of files and the duration. It
> never sends file names, paths, code or anything that identifies you.
> The event is sent in the background and never changes the result of the
> command. If you are offline or the server is down, nothing happens.
>
> To turn it off, set `ALEJANDRA_TELEMETRY=0` (also honored: `DO_NOT_TRACK=1`).
> The exact event is in [TELEMETRY.md](./TELEMETRY.md).

Recommendations:

- Honor `DO_NOT_TRACK=1` as well as our own variable. It is a known
  convention and removes a reason for complaints.
- Skip the event when a CI variable is set? No: CI counts are useful, so
  keep it on, but say so in the text. This is a product choice for Kevin.
- Print a one-time notice on first run? Many tools do (for example Next.js).
  It costs trust the other way if hidden. Recommended: print one line to
  stderr only on an interactive terminal, once per machine, and never in
  CI or pipes, so editor and pre-commit output stays clean.
- Do not call it "tracking". Say "usage counts".
- Never put telemetry in the formatting library crate. Only the CLI sends
  events, so library users and the WebAssembly playground send nothing.
- Quota note for the receiving app: one write per run is the worst case.
  Batch or sample on the server side. Estimate at 10x, 100x and 1000x
  before launch.

## 7. How to describe the stability promise

Today the README says experimental options are outside the public API.
The new plan moves them into the public API. Proposed text:

> ### Stability
>
> Alejandra follows [semver](https://semver.org/). The public API is:
>
> - the formatting style,
> - the lint rules, their names and their default severity,
> - the CLI: commands, flags, exit codes and output formats,
> - the configuration file and every option in it,
> - the telemetry event format.
>
> A change that alters the formatted output of valid code, removes or
> renames a lint rule, or changes an option is a major release. A new lint
> rule is a minor release and starts as a warning. A fix never changes the
> meaning of your code.

Notes:

- "Experimental" disappears from the README. The section title
  "(experimental) Configuration Options" becomes "Configuration".
- The CLI flag `--experimental-config` should keep working as a hidden
  alias for one major version, and the new name (`--config`) is stable.
  Keep the old name in the CHANGELOG as deprecated.
- Be careful with the promise on lint rules: a new rule makes `check`
  fail on code that passed before. Mitigation: new rules ship as warnings
  and `alejandra check` fails only on a documented set. Kevin should
  confirm this policy.
- Do not promise the Rust library API until the crates are on crates.io.
  Kevin deferred that. Say "CLI and files" now.

## 8. Logo direction

Today the project has a nail-polish emoji and plain text. Three
directions, to use with option A:

1. **Polish, then precision.** Keep the nail-polish bottle. Add a small
   check mark in the label. Same tone as today, new meaning.
2. **Brush stroke with a bracket.** A single brush stroke that also looks
   like `{ }`. Reads as "styled code". Works at 16 px.
3. **Monogram "A" built from three lines** (format, lint, check). Most
   abstract, least tied to the old identity.

Recommendation: direction 1 for the first release. It costs the least and
keeps the recognition the project already has. Use the existing Utilarium
icon style rules if Kevin wants the logo on utilarium.app; the Alejandra
site itself stays on kamadorueda.com. Real art needs a design round; this
document does not make the files.

## 9. Security scanning wording

Do not use "SAST" in the first release headline. Call it "security
checks" and ship only rules we can explain in one line (for example: fetch
without a hash, `builtins.fetchurl` on an HTTP URL, `curl | sh` in a
script string, `allowUnfree` and `permittedInsecurePackages` that are
broad). Add the word "SAST" in the website and topics only when at least 5
such rules exist and run clean on nixpkgs.

## 10. What needs Kevin

1. Pick the brand option (A, B or C).
2. Pick the logo direction (1, 2 or 3), or ask for a design round.
3. Confirm the telemetry text, the `DO_NOT_TRACK` choice, and the
   first-run notice.
4. Confirm the stability promise for lint rules (new rules as warnings).
5. Approve the exact public text before it goes into the README, the
   GitHub description, topics and the website. Nothing public changes
   until then.
