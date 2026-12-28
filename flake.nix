{
  description = "The Uncompromising Nix Code Formatter";

  inputs = {
    fenix.url = "github:nix-community/fenix";
    fenix.inputs.nixpkgs.follows = "nixpkgs";

    flakeCompat.url = "github:edolstra/flake-compat";
    flakeCompat.flake = false;

    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable-small";
  };

  outputs = inputs: let
    commit = inputs.self.shortRev or "dirty";
    date = inputs.self.lastModifiedDate or inputs.self.lastModified or "19700101";
    version = "6.1.0+${builtins.substring 0 8 date}.${commit}";

    nixpkgsForHost = host:
      import inputs.nixpkgs {
        overlays = [overlay];
        system = host;
      };

    nixpkgs."aarch64-darwin" = nixpkgsForHost "aarch64-darwin";
    nixpkgs."aarch64-linux" = nixpkgsForHost "aarch64-linux";
    nixpkgs."i686-linux" = nixpkgsForHost "i686-linux";
    nixpkgs."x86_64-darwin" = nixpkgsForHost "x86_64-darwin";
    nixpkgs."x86_64-linux" = nixpkgsForHost "x86_64-linux";

    fenix."x86_64-linux" = inputs.fenix.packages."x86_64-linux";

    overlay = final: prev: {
      alejandra = final.rustPlatform.buildRustPackage {
        pname = "alejandra";
        inherit version;
        src = ./.;
        cargoLock.lockFile = ./Cargo.lock;

        # Remove the symbol table too: the default only strips debug info,
        # which leaves the static binaries about 14% bigger.
        stripAllList = ["bin"];

        passthru.tests = {
          version = final.testVersion {package = prev.alejandra;};
        };

        meta = {
          description = "The Uncompromising Nix Code Formatter.";
          homepage = "https://github.com/kamadorueda/alejandra";
          license = final.lib.licenses.unlicense;
          maintainers = [final.lib.maintainers.kamadorueda];
          platforms = final.lib.systems.doubles.all;
          mainProgram = "alejandra";
        };
      };
    };

    buildBinariesForHost = host: pkgs: let
      binaries = builtins.listToAttrs (
        builtins.map (pkg: {
          name = "alejandra-${pkg.stdenv.targetPlatform.config}";
          value = pkg;
        })
        pkgs
      );
    in
      binaries
      // {
        "alejandra-binaries" = nixpkgs.${host}.linkFarm "alejandra-binaries" (
          nixpkgs.${host}.lib.mapAttrsToList
          (name: binary: {
            inherit name;
            path = "${binary}/bin/alejandra";
          })
          binaries
        );
        "default" = builtins.elemAt pkgs 0;
      };
    extraChecks = host: let
      pkgs = nixpkgs.${host};
    in
      {
        clippy = pkgs.alejandra.overrideAttrs (old: {
          pname = "alejandra-clippy";
          nativeBuildInputs = old.nativeBuildInputs ++ [pkgs.clippy];
          doCheck = false;
          buildPhase = ''
            runHook preBuild
            cargo clippy --offline --workspace --all-targets -- -D warnings
            runHook postBuild
          '';
          installPhase = "touch $out";
          passthru = {};
        });
        nix-formatted = pkgs.runCommand "alejandra-nix-formatted" {} ''
          cd ${./.}
          find . -name '*.nix' \
            -not -path './src/alejandra/tests/cases/*' \
            -not -path './src/alejandra_cli/tests/inputs*/*' \
            -not -path './src/alejandra_lint/tests/cases/*' \
            -not -path './src/alejandra_cli/tests/gitignore/*' \
            -not -path '*/node_modules/*' \
            -print0 \
            | xargs -0 ${pkgs.alejandra}/bin/alejandra --check --quiet
          touch $out
        '';
      }
      // pkgs.lib.optionalAttrs (host == "x86_64-linux") {
        # rustfmt.toml uses unstable options, so this needs the nightly rustfmt
        rustfmt =
          pkgs.runCommand "alejandra-rustfmt" {
            nativeBuildInputs = [fenix."x86_64-linux".latest.rustfmt];
          } ''
            cd ${./.}
            find src -name '*.rs' -print0 | xargs -0 rustfmt --check
            touch $out
          '';
      };
  in rec {
    # `nix flake check` is the verification command: it builds every package
    # (which runs the tests of the workspace) and runs the checks below.
    checks."aarch64-darwin" = packages."aarch64-darwin";
    checks."aarch64-linux" = packages."aarch64-linux" // extraChecks "aarch64-linux";
    checks."i686-linux" = packages."i686-linux";
    checks."x86_64-darwin" = packages."x86_64-darwin";
    checks."x86_64-linux" = packages."x86_64-linux" // extraChecks "x86_64-linux";

    defaultPackage."aarch64-darwin" = packages."aarch64-darwin"."alejandra-aarch64-apple-darwin";
    defaultPackage."aarch64-linux" = packages."aarch64-linux"."alejandra-aarch64-unknown-linux-gnu";
    defaultPackage."i686-linux" = packages."i686-linux"."alejandra-i686-unknown-linux-gnu";
    defaultPackage."x86_64-darwin" = packages."x86_64-darwin"."alejandra-x86_64-apple-darwin";
    defaultPackage."x86_64-linux" = packages."x86_64-linux"."alejandra-x86_64-unknown-linux-gnu";

    devShell."x86_64-linux" = with nixpkgs."x86_64-linux";
      mkShell {
        name = "alejandra";
        packages = [
          cargo-bloat
          cargo-deny
          cargo-license
          cargo-tarpaulin
          jq
          inputs.fenix.packages."x86_64-linux".latest.rustfmt
          inputs.fenix.packages."x86_64-linux".stable.toolchain
          nodejs
          prettier
          perf
          shellcheck
          shfmt
          treefmt
          yarn
        ];
      };

    inherit overlay;
    overlays.default = overlay;

    packages."aarch64-darwin" = with nixpkgs."aarch64-darwin";
      buildBinariesForHost "aarch64-darwin" [
        alejandra
      ];
    packages."aarch64-linux" = with nixpkgs."aarch64-linux";
      buildBinariesForHost "aarch64-linux" [
        alejandra
        pkgsStatic.alejandra
      ];
    packages."i686-linux" = with nixpkgs."i686-linux";
      buildBinariesForHost "i686-linux" [
        alejandra
      ];
    packages."x86_64-darwin" = with nixpkgs."x86_64-darwin";
      buildBinariesForHost "x86_64-darwin" [
        alejandra
      ];
    packages."x86_64-linux" = with nixpkgs."x86_64-linux";
      (buildBinariesForHost "x86_64-linux" [
        alejandra
        pkgsStatic.alejandra

        pkgsCross.aarch64-multiplatform.pkgsStatic.alejandra
        # Temporarily disabled to speed up release
        # pkgsCross.armv7l-hf-multiplatform.pkgsStatic.alejandra
        # pkgsCross.gnu32.pkgsStatic.alejandra
        # pkgsCross.raspberryPi.pkgsStatic.alejandra
      ])
      // {
        "alejandra-vscode-vsix" = stdenv.mkDerivation {
          pname = "alejandra-vscode-vsix";
          inherit version;
          src = ./integrations/vscode;
          offlineCache = fetchYarnDeps {
            yarnLock = ./integrations/vscode/yarn.lock;
            hash = "sha256-YbfKBXZchZjev+MUc9v/kBTgg5GcBET3/n6Pfk4mm3k=";
          };
          nativeBuildInputs = [
            yarnConfigHook
            nodejs
          ];
          buildPhase = ''
            runHook preBuild
            node_modules/.bin/vsce package --no-dependencies --out alejandra.vsix
            runHook postBuild
          '';
          installPhase = ''
            runHook preInstall
            install -Dm444 alejandra.vsix $out/alejandra.vsix
            runHook postInstall
          '';
        };
        "check" = writeShellApplication {
          name = "check";
          runtimeInputs = [
            cargo-deny
            cargo-tarpaulin
            curl
            nodejs
            sops
            fenix."x86_64-linux".latest.rustfmt
            fenix."x86_64-linux".stable.toolchain
            git
            shellcheck
            shfmt
            stdenv.cc
          ];
          text = ''
            exec bash ${./scripts/check.sh} "$@"
          '';
        };
        "coverage" = writeShellApplication {
          name = "coverage";
          runtimeInputs = [
            fenix."x86_64-linux".stable.toolchain
            cargo-tarpaulin
            curl
            git
            nodejs
            sops
            stdenv.cc
          ];
          text = ''
            exec bash ${./scripts/coverage.sh} "$@"
          '';
        };
        "test" = writeShellApplication {
          name = "test";
          runtimeInputs = [
            fenix."x86_64-linux".stable.toolchain
            cargo-tarpaulin
            curl
            git
            nodejs
            sops
            stdenv.cc
          ];
          text = ''
            exec bash ${./scripts/test.sh} "$@"
          '';
        };
        "build-wasm" = writeShellApplication {
          name = "build-wasm";
          runtimeInputs = [
            (fenix."x86_64-linux".combine [
              fenix."x86_64-linux".latest.rustc
              fenix."x86_64-linux".latest.toolchain
              fenix."x86_64-linux".targets."wasm32-unknown-unknown".latest.rust-std
            ])
            binaryen
            pkg-config
            openssl
            wasm-pack
          ];
          text = ''
            target="''${1:-web}"
            case "''${target}" in
              web|nodejs) ;;
              *) echo "unsupported wasm target: ''${target}" >&2; exit 2 ;;
            esac
            cd src/alejandra_wasm
            wasm-pack build --target "''${target}"
          '';
        };
      };
  };
}
