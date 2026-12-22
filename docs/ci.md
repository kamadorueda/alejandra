# Check Nix files in CI

`alejandra check .` checks the format and lints in one command.
It exits with 0 if all is clean, 2 if it finds something, and 1 on an error.
These recipes use the release 6.1.0.

## GitHub Actions

Download the static binary of a release and verify it:

```yaml
name: nix
on: [pull_request, push]
jobs:
  alejandra:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v5
      - name: Install Alejandra
        run: |
          url=https://github.com/kamadorueda/alejandra/releases/download/6.1.0
          curl -sSfLO "$url/alejandra-x86_64-unknown-linux-musl"
          curl -sSfL "$url/SHA256SUMS" \
            | grep ' alejandra-x86_64-unknown-linux-musl$' \
            | sha256sum -c -
          install -D -m 755 alejandra-x86_64-unknown-linux-musl \
            "$HOME/.local/bin/alejandra"
          echo "$HOME/.local/bin" >> "$GITHUB_PATH"
      - name: Check format and lint
        run: alejandra check .
```

To show the lint problems on the changed lines of a pull request,
add a step:

```yaml
      - run: alejandra lint --format github .
```

### Code scanning (SARIF)

GitHub can show the lint problems in the Security tab. This needs
code scanning (free on public repositories).

```yaml
    permissions:
      contents: read
      security-events: write
    steps:
      # ... checkout and install as above
      - name: Lint
        run: |
          status=0
          alejandra lint --format sarif . > alejandra.sarif || status=$?
          # 2 means "problems found": the upload reports them.
          [ "$status" = 0 ] || [ "$status" = 2 ]
      - uses: github/codeql-action/upload-sarif@v3
        with:
          sarif_file: alejandra.sarif
```

## Pre-commit

```yaml
repos:
  - repo: https://github.com/kamadorueda/alejandra
    rev: 6.1.0
    hooks:
      - id: alejandra-system
      - id: alejandra-lint-system
```

Both hooks need `alejandra` in the `PATH`.

## Flake check

```nix
{
  inputs.nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
  inputs.alejandra.url = "github:kamadorueda/alejandra/6.1.0";
  inputs.alejandra.inputs.nixpkgs.follows = "nixpkgs";

  outputs = {
    self,
    nixpkgs,
    alejandra,
  }: {
    checks.x86_64-linux.alejandra = nixpkgs.legacyPackages.x86_64-linux.runCommand "alejandra" {} ''
      ${alejandra.defaultPackage.x86_64-linux}/bin/alejandra check ${self}
      touch $out
    '';
  };
}
```

Run it with `nix flake check`.

## GitLab CI

```yaml
alejandra:
  image: debian:stable-slim
  before_script:
    - apt-get update -qq && apt-get install -y -qq curl ca-certificates
    - url=https://github.com/kamadorueda/alejandra/releases/download/6.1.0
    - curl -sSfLO "$url/alejandra-x86_64-unknown-linux-musl"
    - curl -sSfL "$url/SHA256SUMS" | grep ' alejandra-x86_64-unknown-linux-musl$' | sha256sum -c -
    - install -m 755 alejandra-x86_64-unknown-linux-musl /usr/local/bin/alejandra
  script:
    - alejandra check .
```
