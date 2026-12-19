# How to contribute

Note that Alejandra is and has always been
[public domain software](https://stpeter.im/writings/essays/publicdomain.html).
Unless explicitly stated by you,
contributing implies licensing those contributions under the same [license](./UNLICENSE).
For more information please visit https://unlicense.org/.

# Opening Issues

Feel free to speak your mind :)

# Submitting changes

If your contribution has the potential to be controversial or subjective,
please open an issue first so that we can discuss it first.

Otherwise just feel free to contribute anything you want
(if it makes the project _better_).

# Running the checks

`nix flake check` is the verification command.
It builds every package (which runs the tests of the workspace)
and checks rustfmt, clippy and that the repository's own .nix files are formatted.
There is no other CI: run it before you open a pull request.

`nix run .#check` (`scripts/check.sh`) runs rustfmt, clippy, the tests,
shfmt and shellcheck on the shell scripts
and checks that the repository's own .nix files are formatted.
Add `--nixpkgs DIR` to also run `scripts/check-nixpkgs.sh` on a nixpkgs checkout.

`nix run .#check` also covers the wasm crate, the shell scripts,
and the licenses and advisories (`cargo deny`).

# Coverage

`nix run .#coverage` measures the test coverage with cargo-tarpaulin and uploads it to
[Utilarium Coverage](https://coverage.utilarium.app/), which feeds the badge of the README.
The upload needs a token, found in this order:

1. the environment variable `COVERAGE_TOKEN`;
2. the encrypted file `scripts/coverage-token.sops.yaml` (age, recipients in `.sops.yaml`),
   when `sops` is installed and the runner has a key that can decrypt it.

Without a token the upload is skipped, and a failed upload never fails the run.
`nix run .#check` runs the coverage and the upload at its end only when it finds a token,
so a run by a maintainer updates the badge and a run by anyone else is unchanged.

`nix run .#test` runs the tests and then the same best-effort coverage upload, so any run
(a maintainer, or an agent that can decrypt the token file) that runs the tests also
updates the badge. Set `COVERAGE_UPLOAD=0` to turn the upload off in `.#test`, `.#check` and `.#coverage`.

The upload keeps the data tied to commits of `main`: a plain run uploads `HEAD` only when it is on
`main` with no uncommitted changes and Coverage does not have it yet. A run on another branch
measures but does not upload, because rebasing onto `main` gives its commits new ids.
`nix run .#coverage -- --main` is the catch-up: it measures the tip of `origin/main` in a temporary
worktree and uploads it, unless Coverage already has that commit. Run it after `main` moves.
`bash scripts/coverage.test.sh` tests this logic with stubs (`nix run .#check` runs it).

# Checking against nixpkgs

`scripts/check-nixpkgs.sh [--formatter BIN] [--nixpkgs DIR] [PATH...]`
formats a copy of nixpkgs (or only the given `PATH`s) twice and reports
the files that change on the second run and the files whose meaning changes
according to `nix-instantiate --parse`, and exits with an error if there are any.
Add `--compare OTHER_BIN` to count the lines that differ between two formatters.

`scripts/check-lint-nixpkgs.sh [--linter BIN] [--nixpkgs DIR] [PATH...]`
runs `alejandra lint` on a copy of nixpkgs. It exits with an error if a rule
that had no hit in nixpkgs has one now, or if `lint --fix` leaves a fix
when it runs a second time. `scripts/check.sh --nixpkgs DIR` runs it too.

# Maintainers zone

## Release process

Dependabot (`.github/dependabot.yml`) opens weekly pull requests
for the Cargo, Nix flake and VS Code extension dependencies.
Merging those pull requests is the routine way to update
dependencies; the manual update in step 1 below is still the
fallback. After a VS Code extension update, set the `hash` of
`fetchYarnDeps` in `flake.nix` to `lib.fakeHash`, run
`nix build .#alejandra-vscode-vsix`, and copy the hash it reports.

1. Update dependencies with:

   ```sh
   cargo update
   nix flake update
   pushd integrations/vscode/
     yarn upgrade
   popd
   ```

1. Update the [changelog](./CHANGELOG.md).
1. Tag the project with git.
1. Publish to crates.io, in this order (each crate needs the one before it
   on the index): `cargo publish -p alejandra`,
   `cargo publish -p alejandra_lint`, `cargo publish -p alejandra_cli`.
   `cargo install alejandra_cli` installs the command line tool.
