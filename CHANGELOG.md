# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [6.1.0] - 2026-12-19

New options for the style, a sort comment, and a packaging fix.
The default style does not change: every new option is off by default.

### Added

- `strict` configuration option: Alejandra ignores the line breaks of the
  input that only hint the layout. A list, or a set with one item, that has
  no comments is written on one line, and a line break after `=` is not kept.
  [#352](https://github.com/kamadorueda/alejandra/issues/352)
- `# alejandra-sort`: a comment, first in an attribute set that has no other
  comment, that sorts the items of the set by their attribute path.
  [#276](https://github.com/kamadorueda/alejandra/issues/276)
- `concat_without_indent` configuration option: a `//` or `++` whose first
  operand is a set, a list or a string on many lines starts on the line of
  `=`, with the operators at the level of the key.
  [#389](https://github.com/kamadorueda/alejandra/issues/389)
- `indent_arguments` configuration option: the arguments of a function
  application on many lines are indented one level more than the function.
  [#221](https://github.com/kamadorueda/alejandra/issues/221)
- `semicolon_on_new_line` configuration option: the `;` of a value on many
  lines that starts below `=` goes on a line of its own, at the level of the
  key.
  [#350](https://github.com/kamadorueda/alejandra/issues/350)

### Fixed

- `alejandra_cli` can be published to crates.io, so `cargo install
  alejandra_cli` works.
  [#449](https://github.com/kamadorueda/alejandra/issues/449)

## [6.0.1] - 2026-12-16

### Removed

- The anonymous usage count that 6.0.0 added: Alejandra does not send any
  data now. The command line tool no longer makes any network request, and
  `ALEJANDRA_NO_TELEMETRY` and `DO_NOT_TRACK` have no effect because there is
  nothing to turn off. The binary is smaller, because the HTTP and TLS
  libraries are gone.
  [#597](https://github.com/kamadorueda/alejandra/issues/597)

## [6.0.0] - 2026-12-16

Alejandra is now a formatter and a linter.
This is a major release because the default style changed in two places
(see "Fixed"), the minimum Rust version is now 1.88,
and `Config` and `Indentation` are `#[non_exhaustive]` (see "Changed").
Run `alejandra` again on your code, and expect a diff
in the files that you check with `alejandra --check`.

### Added

- `alejandra lint`: finds problems in Nix code, with 24 rules
  (unused names, undefined variables, duplicate attributes and arguments,
  deprecated syntax and builtins, unpinned downloads, and more).
  Each rule is a real problem at least 95% of the time, and was run on
  all of nixpkgs. `--fix` applies the fixes that keep the meaning of the code.
  Output formats: text, `json`, `github` and `sarif`.
  Silence a rule with `# alejandra: ignore rule-name`.
  See [LINT.md](./LINT.md).
- `alejandra check`: `alejandra fmt --check` and `alejandra lint` in one
  command, for CI.
- `alejandra lsp`: a Language Server Protocol server that shows the lint
  problems, offers their fixes and formats the file.
- Commands (`fmt`, `lint`, `check`, `lsp`) are clap subcommands.
  `alejandra [PATHS]` still formats.
- The online playground (alejandra.kamadorueda.com) shows lint results.
- `--config` and the `ALEJANDRA_CONFIG` environment variable:
  the configuration file is now a stable part of the public API.
- Selective exclusion of formatting: code on a line containing a
  `# alejandra-disable-line` comment, or between
  `# alejandra-disable-start` and `# alejandra-disable-end` comments, is
  kept verbatim instead of being reformatted.
  [#292](https://github.com/kamadorueda/alejandra/issues/292)
- Anonymous usage count: when a run finishes, the CLI sends one tiny count
  (the job, `format` or `check`, the version, your OS family and how many
  files were processed) to `alejandra.kamadorueda.com`.
  It never sends file names, paths or code, and nothing inside a Nix build,
  in CI, or for stdin. It never slows or fails a run.
  Turn it off with `ALEJANDRA_NO_TELEMETRY=1` or `DO_NOT_TRACK=1`.
  See "Privacy" in the README.

### Changed

- `Config` and `Indentation` of the `alejandra` library are
  `#[non_exhaustive]`, so a new option is not a breaking change any more.
  Build a `Config` with `Config::default()` and set its fields.
- The minimum supported Rust version is 1.88.
- `--experimental-config` is deprecated: it works as an alias of
  `--config` and prints a warning.

### Fixed

- A line break after the arguments of a function written as `{ ... }:` is
  kept when another function follows, so chained arguments do not disappear
  at the end of the `}:` line. Empty lines are kept too.
  [#241](https://github.com/kamadorueda/alejandra/issues/241)
- Multiline binary expressions are formatted as in the rest of the code.
  [#260](https://github.com/kamadorueda/alejandra/pull/260)
- `# alejandra: ignore` after a string that has a `#` on the same line
  works.

## [5.0.0] - 2026-12-08

This is a major release because the default style changed:
about 15% of the files of a sample of nixpkgs format differently
than with 4.1.0 (see "Changed" and "Fixed").
Run `alejandra` again on your code, and expect a diff
in the files that you check with `alejandra --check`.

<!--
Types of changes
- Added for new features.
- Changed for changes in existing functionality.
- Deprecated for soon-to-be removed features.
- Removed for now removed features.
- Fixed for any bug fixes.
- Security in case of vulnerabilities.
-->

### Added

- (experimental) A `let_on_new_line` configuration option:
  a `let ... in` on many lines starts on a line of its own,
  indented one level more than the expression it belongs to,
  instead of `a = let`. At the top of a file and in the body of a top-level
  function, `let` stays at the start of the line.
  [#257](https://github.com/kamadorueda/alejandra/issues/257)
- Files that `.gitignore` files ignore are skipped
  when Alejandra searches a directory (`alejandra .`).
  It also reads the `.gitignore` files of parent directories,
  `.git/info/exclude` and the global git ignore file.
  A file or directory named on the command line is always formatted.
  Use `--no-gitignore` to format ignored files too.
  [#428](https://github.com/kamadorueda/alejandra/issues/428)
- (experimental) A `preserve_one_line_attr_sets` configuration option:
  attribute sets written on one line stay on one line.
  [#494](https://github.com/kamadorueda/alejandra/issues/494)
- (experimental) An `if_then_on_one_line` configuration option:
  `then` ends the line of `if`, each branch goes on its own lines,
  indented, and `else` is at the level of `if`.
  [#353](https://github.com/kamadorueda/alejandra/issues/353)

### Changed

- A line break after `=` is kept when the input has it
  and the value is a string or a function
  that would make the line longer than 80 characters.
  [#368](https://github.com/kamadorueda/alejandra/issues/368)
  [#271](https://github.com/kamadorueda/alejandra/issues/271)
- The same for a function application
  whose first line would make the line longer than 80 characters.
  [#386](https://github.com/kamadorueda/alejandra/issues/386)
- A chain of `with` (or `assert`) on more than one line
  starts on its own line after `=`,
  so the second `with` is not at the level of the key.
  [#258](https://github.com/kamadorueda/alejandra/issues/258)
- One empty line between function arguments is kept,
  like in attribute sets and lists,
  so arguments can be put in groups.
  [#344](https://github.com/kamadorueda/alejandra/issues/344)
- Parse errors show the line and column where they start
  (`at line 4, column 11`) in place of a byte range (`at 66..70`).
  When a `;` is missing, they also show where the code
  on the lines before ends (`after line 3, column 20`),
  because the parser finds the error only on the next line.
  [#351](https://github.com/kamadorueda/alejandra/issues/351)
- A block comment on one line (`/* sh */`) stays on one line, as it is.
  Between `=` and a string, with no line break,
  it stays in its place (`a = /* sh */ ''...'';`),
  so editors can use it as a language hint.
  The same is true between a function and a string argument
  (`writeShellScript "x" /* sh */ ''...''`).
  [#366](https://github.com/kamadorueda/alejandra/issues/366)
  [#429](https://github.com/kamadorueda/alejandra/issues/429)
- Function arguments go on separate lines
  when one of them has a default value (`x ? default`),
  so the default is easy to see:
  `{nixpkgs ? import <nixpkgs> {}}:` becomes three lines.
  [#472](https://github.com/kamadorueda/alejandra/issues/472)
- `f <| x` stays on one line with the start of `x`,
  like the application `f (x)`, when the input has no line break around `<|`:
  `a = attrsOf <| submodule {` instead of `attrsOf` and `<| submodule {`
  on separate lines.
  [#467](https://github.com/kamadorueda/alejandra/issues/467)
- An empty line before `else` is kept,
  to separate the branches of a long `if`.
  [#222](https://github.com/kamadorueda/alejandra/issues/222)
- After a comment between the arguments of a function, the following arguments
  stay one per line instead of collapsing into `final: prev: ...`.
  [#375](https://github.com/kamadorueda/alejandra/issues/375)
- The Nix parser rnix is upgraded to 0.15.1 (and rowan to 0.17.0).
  The output is the same on all of nixpkgs;
  an empty dynamic attribute such as `{}.${}` is now a parse error, as in Nix.
  [#363](https://github.com/kamadorueda/alejandra/issues/363)
- An `inherit` with a source in parentheses that spans several lines
  (an attribute set, a list, a function call that ends with one)
  keeps the names on the line of the closing bracket
  (`inherit (f {` ... `}) a b c;`) when there are no comments
  and the line stays within 80 characters.
  [#367](https://github.com/kamadorueda/alejandra/issues/367)
- A multi-line `let` after `assert` or `with` goes on its own line,
  at the indentation of the `assert` or `with`.
  [#257](https://github.com/kamadorueda/alejandra/issues/257)
- With `indentation = "Tabs"`, an `inherit` source that is a function call
  hangs like the other sources, and a function call, lambda or `with` in
  parentheses or after `=` is laid out as with spaces.
  Code that uses tabs can change a lot on the first run after upgrading.
  [#367](https://github.com/kamadorueda/alejandra/issues/367)

### Fixed

- With `space_around_brackets = true`,
  function arguments on one line get spaces inside the braces too:
  `{ foo }: ...` instead of `{foo}: ...`.
  [#540](https://github.com/kamadorueda/alejandra/issues/540)
- Indented strings with text right after the opening `''`
  are kept as written,
  instead of getting spaces after the `''` and extra indentation.
  [#399](https://github.com/kamadorueda/alejandra/issues/399)
  [#62](https://github.com/kamadorueda/alejandra/issues/62)
- Formatting a file now gives the final result on the first run:
  function applications and lambdas in `else` branches
  no longer change layout when the output is formatted again.
  [#250](https://github.com/kamadorueda/alejandra/issues/250)
- Comments that end with a lone carriage return (`\r`) no longer fail to parse,
  matching how Nix reads them.
  [#411](https://github.com/kamadorueda/alejandra/issues/411)
- Spaces around `.` in attribute paths and selections are now removed (#469).
- A comment at the end of a file no longer gets an extra blank line after it (#412).
- The `alejandra` pre-commit hook failed to install with
  "found a virtual manifest at `Cargo.toml` instead of a package manifest".
  [#501](https://github.com/kamadorueda/alejandra/issues/501)
- `cargo install` failed to compile, because it ignores `Cargo.lock`
  and picked rnix 0.15, which needs another rowan version.
  rnix is now pinned to 0.14.0.
- A comment at the top of a function body is now indented with the body (#383).
- A comment at the end of a line inside a function application, `assert` or `with`
  no longer adds a blank line with trailing spaces after it.
  [#407](https://github.com/kamadorueda/alejandra/issues/407)
- A line that holds only a tab in an indented string (`''...''`),
  for example the last line before the closing `''`,
  is no longer removed or left out of the indentation,
  which changed the value of the string.
- A newline after a dot in an attribute path no longer leaves a trailing space.
- Spaces around `.` in attribute paths and selections are now also removed
  when the path has a comment.
- A lone carriage return (`\r`) in a block comment is now a line break when
  the comment is reflowed, instead of staying as a raw `\r`.
- The last argument of a function call no longer loses its indentation after
  an argument that is a function with a comment in its body.
- A comment at the top of a function body is now also indented with the body
  when the body is an attribute set, list, string or `let`.
- Comments between the expression and the `;` of `assert` and `with`
  are no longer deleted.
- Parentheses around a value in a binding, such as `a = (b c );`,
  are removed on the first run instead of the second.

## [4.1.0] - 2026-10-17

### Added

- (experimental) A `space_around_brackets` configuration option.
- The WASM `format` function accepts an optional configuration
  and returns formatter errors.
- The `build-wasm` app accepts the wasm-pack target (`web` or `nodejs`).
- Homebrew installation instructions.
- Thank you messages for HigherOrderLogic, Jan T. Sott, Jonathan Ringer
  and icefery.

### Changed

- Recursion depth is controlled for faster formatting.
- The WASM package moved into `src/` and its tests run in CI.
- Website links point to alejandra.kamadorueda.com.
- Upgraded dependencies to their latest version.

### Fixed

- Multiline strings are not indented with tabs
  when tab indentation is used, because Nix keeps leading tabs (#474).
- Trailing whitespace in multiline strings is kept (#409, #442).
- Comment re-indentation uses the configured indentation.
- The WASM `format` function returns an error
  instead of the unformatted input when the input does not parse.

## [4.0.0] - 2025-04-10

### Added

- (experimental) Configurable indentation (two spaces, four spaces and tabs).
- Pipe operators (`a |> b` and `a <| b`) are now supported.
- Doc comments (`/**  */`) are handled more graciously.

### Changed

- Upgraded dependencies to its latest version.

## [3.1.0] - 2024-11-03

### Added

- Thank you messages for the different people
  who have helped improving Alejandra.
- Pre-commit hooks with no prerequisites and instructions on how to update the pre-commit hooks.
- A meta.mainProgram to our `flake.nix`.
- Refreshed docs (updated moved links, integrations instructions, maintainer instructions).

### Changed

- The pre-commit option `alejandra` was renamed to `alejandra-nix`.
- Upgraded dependencies to its latest version.
- Blank lines are no longer added after comments in `inherit`.

### Fixed

- A syntax error in one of the pre-commit hooks.

## [3.0.0] - 2022-08-14

### Added

- Different levels of --quiet by repeating the `-q` flag,
  which makes Vim users have a better formatting experience by using `:%!alejandra -qq` to format the current buffer,
  specially when the file has syntax errors.
- The possibility for companies to promote their business
  by placing an add at the end of Alejandra's terminal output, and thank you messages for the sponsors of the project.

  You can obtain this benefits in @kamadorueda's [sponsor page](https://github.com/sponsors/kamadorueda).

- Thank you messages for the different people
  who have helped improving Alejandra.

### Changed

- Now big files are formatted first,
  making faster the formatting process
  when using many threads and
  when formatting a big file is slower
  than formatting all the other smaller files in the repository.
  For instance in Nixpkgs.
- The CLI was simplified,
  removing the elements that people find less useful
  and polishing those that people use the most.
  The screen is not cleared anymore.
- Upgraded dependencies to its latest version.

### Fixed

- The name displayed in the CLI application used to be `alejandra_cli`,
  now it is `Alejandra`.
- Typos here and there.

## [2.0.0] - 2022-07-13

### Added

- A [Style Guide](./STYLE.md),
  explaining why certain decisions were taken
  and why they are optimal
  from a productive Nix hacker point of view.

  This guide is a work in progress,
  but the aim is that it eventually documents
  all of the aspects of the Nix language,
  so that we all have the peace of mind
  that comes from knowing that the style in Alejandra
  is the way it is for a reason.

- Integration guides for: Neovim and GNU Emacs.
- Published Alejandra as [a crate](https://crates.io/crates/alejandra),
  and added API [documentation](https://docs.rs/alejandra/)
  so other tools and integrations can be built in top of it.

### Changed

- Now running: `$ alejandra -` formats stdin,
  as [POSIX](https://pubs.opengroup.org/onlinepubs/009695399/basedefs/xbd_chap12.html#tag_12_02)
  suggests.
- Comments are now indented by a multiple of 2
  [issues/294](https://github.com/kamadorueda/alejandra/issues/294):

  Previously
  (notice how some lines are indented with 3 and 5 spaces):

  ```nix
  /*
   Bla bla bla.

   More bla:
     - Bla bla
     - Bla
   */
  123
  ```

  Now (all lines are indented to 2 and 4 spaces):

  ```nix
  /*
  Bla bla bla.

  More bla:
    - Bla bla
    - Bla
  */
  123
  ```

  This makes it easier to write comments on major code editors,
  where a `<TAB>` (or `<Shift>+<Tab>`)
  moves the cursor/content to the next multiple of 2,
  and so indenting the comment contents
  to an odd number of spaces (like 3, 5, 7)
  is uncomfortable and unproductive.

  This change also allows cooperation
  with other tools
  like [EditorConfig](https://editorconfig.org/),
  to further exercise good practices over a codebase.

- Updated dependencies to its latest version.

### Fixed

- Empty lines in comments are now effectively empty,
  avoiding git from warning about extra whitespace:
  [issues/314](https://github.com/kamadorueda/alejandra/issues/314).

## [1.5.0] - 2022-06-22

### Changed

- Updated dependencies to its latest version.

## [1.4.0] - 2022-05-19

### Added

- A pre-commit hook (requires Alejandra to be installed in the host).

## [1.3.0] - 2022-05-09

### Added

- A pre-commit hook (requires Nix to be installed in the host).

### Changed

- Updated dependencies to its latest version.

## [1.2.0] - 2022-04-05

### Added

- A new i686-linux system to the flake.
- `apps.${system}.default` to the Flake
  so that newer versions of Nix
  understand this instead of `defaultApp.${system}`.

### Fixed

- A typo in the documentation where `aarch64-linux` appeared twice
  and `aarch64-darwin` didn't.

### Security

- New CVEs were discovered in the third party dependencies of our website:
  https://kamadorueda.github.io/alejandra/
  and so we updated those front-end dependencies to their latest version.

## [1.1.0] - 2022-03-10

### Added

- Emacs integration instructions.
- A `--quiet` flag to the CLI which hide output details,
  disable the TUI
  and only print error messages.

### Changed

- Updated dependencies to its latest version.

## [1.0.0] - 2022-03-03

### Added

- NixOS installation instructions

### Changed

- The indentation for function applications was improved,
  so that indentation is now correct to the human eye in all cases:

  ```diff
  -  name2 = function arg {
  -    asdf = 1;
  -  }
  -  argument;
  +  name2 =
  +    function arg {
  +      asdf = 1;
  +    }
  +    argument;
  ```

- String interpolations (`"${something}"`)
  now follow the same logic as parentheses (`(something)`),
  since ultimately, they are the same family of elements.

- Parentheses handling logic was rewritten
  and by extension string interpolations as well.

  ```diff
  - (
  -   self: super: {
  -     # ...
  -   }
  - )
  + (self: super: {
  +   # ...
  + })
  ```

  ```diff
  -      builtins.map (
  -        pkg: {
  -          name = "alejandra-${pkg.stdenv.targetPlatform.config}";
  -          value = pkg;
  -        }
  -      )
  +      builtins.map (pkg: {
  +        name = "alejandra-${pkg.stdenv.targetPlatform.config}";
  +        value = pkg;
  +      })
  ```

  ```diff
  -      (
  -        fenix.combine [
  -          fenix.latest.rustc
  -          fenix.latest.toolchain
  -          fenix.targets."wasm32-unknown-unknown".latest.rust-std
  -        ]
  -      )
  +      (fenix.combine [
  +        fenix.latest.rustc
  +        fenix.latest.toolchain
  +        fenix.targets."wasm32-unknown-unknown".latest.rust-std
  +      ])
  ```

  ```diff
     pkgs.writeText "other-modules.json"
     (l.toJSON
  -  (l.mapAttrs
  -  (pname: subOutputs: let
  -    pkg = subOutputs.packages."${pname}".overrideAttrs (old: {
  -      buildScript = "true";
  -      installMethod = "copy";
  -    });
  -  in "${pkg}/lib/node_modules/${pname}/node_modules")
  -  outputs.subPackages))
  +    (l.mapAttrs
  +      (pname: subOutputs:
  +        let
  +          pkg = subOutputs.packages."${pname}".overrideAttrs (old: {
  +            buildScript = "true";
  +            installMethod = "copy";
  +          });
  +        in
  +          "${pkg}/lib/node_modules/${pname}/node_modules")
  +      outputs.subPackages))
  ```

  ```diff
  -  (with a;
  -  /*
  -   comment
  -   */
  -  with b;
  -  with c; {
  -    a = 1;
  -    b = 2;
  -  })
  +  (with a;
  +    /*
  +      comment
  +      */
  +    with b;
  +    with c; {
  +      a = 1;
  +      b = 2;
  +    })
  ```

  In some cases it's possible to insert a newline after the
  opening element (either `(` or `${`) to force a tall formatting.

### Removed

- A few internal position counters, nothing visible from the outside.
- The new features cost a little of runtime speed,
  but anyway we are still pretty fast. ⚡

## [0.7.0] - 2022-02-28

### Added

- Inline comments support in binary operators:
  ```diff
  -      ++
  -      # subsections go last
  +      ++ # subsections go last
  ```
- Inline comments support in `with` and `assert` expressions:
  ```diff
  -  assert (libXft != null) -> libpng != null;
  -  # probably a bug
  -  assert stdenv.isDarwin -> libXaw != null;
  -  # fails to link otherwise
  +  assert (libXft != null) -> libpng != null; # probably a bug
  +
  +  assert stdenv.isDarwin -> libXaw != null; # fails to link otherwise
  +
  ```
- Inline comments support for `if-then-else` expressions:
  ```diff
                  if y ? ${a}
  -                then v x.${a} y.${a}
  -                # both have attr, use merge func
  -                else x.${a}
  -              # only x has attr
  +                then v x.${a} y.${a} # both have attr, use merge func
  +                else x.${a} # only x has attr
  ```
- Inline comments support for `inherit` expressions:
  ```diff
      inherit
        (callPackage ../development/tools/ocaml/ocamlformat {})
  -      ocamlformat
  -      # latest version
  +      ocamlformat # latest version
         ocamlformat_0_11_0
  ```
- Inline comments support for `parenthesis` expressions:
  ```diff
  -        || (
  -          # Accept {} for tests that are unsupported
  +        || ( # Accept {} for tests that are unsupported
            isDerivation x
            && x ? meta.timeout
          );
  ```

### Changed

- Linux binaries now use [mimalloc](https://github.com/microsoft/mimalloc)
  to provide much better performance when formatting Nixpkgs:

  - x86_64-unknown-linux-gnu, 1.3x faster,
    from 0m10.639s to 0m8.381s

  - x86_64-unknown-linux-musl, 15.8x faster,
    from 2m32.686s to 0m9.642s

  - [On QEMU](https://www.qemu.org/) aarch64-unknown-linux-musl,
    4.6x faster,
    from 5m26s to 1m10s

  - [On QEMU](https://www.qemu.org/) armv6l-unknown-linux-musleabihf,
    1.05x faster,
    from 8m7s to 7m41s

  - [On QEMU](https://www.qemu.org/) armv7l-unknown-linux-musleabihf,
    1.15x faster,
    from 5m54s to 5m7s

  - [On QEMU](https://www.qemu.org/) i686-unknown-linux-musl,
    1.07x faster,
    from 2m44s to 2m33s

- After profiling the code as suggested by
  [nnethercote's perf-book](https://nnethercote.github.io/perf-book/profiling.html)
  one critical path of Alejandra was identified an optimized,
  yielding huge performance boosts:

  - x86_64-unknown-linux-gnu, 2.5x faster,
    from 0m8.381s to 0m3.410s

  - x86_64-unknown-linux-musl, 2.3x faster,
    from 0m9.642s to 0m4.134s

  - [On QEMU](https://www.qemu.org/) aarch64-unknown-linux-musl,
    2.4x faster,
    from 1m10s to 0m29s

  - [On QEMU](https://www.qemu.org/) armv6l-unknown-linux-musleabihf,
    1.85x faster,
    from 7m41s to 4m8.399s

  - [On QEMU](https://www.qemu.org/) armv7l-unknown-linux-musleabihf,
    1.88x faster,
    from 5m7s to 2m42.595s

  - [On QEMU](https://www.qemu.org/) i686-unknown-linux-musl,
    1.65x faster,
    from 2m33s to 1m32.671s

  In general this is an algorithmic improvement
  and therefore the following platforms should be faster as well
  by a similar ratio
  (not measured):

  - aarch64-apple-darwin
  - x86_64-apple-darwin

- A `--threads` flag, so you can pick how many formatting threads to spawn.
  Defaults to the number of logical CPUs in your system.

- Position counters were improved to offer an extra 1.13x speedup.

## [0.6.0] - 2022-02-25

### Added

- A `--check` flag, which makes Alejandra emit an exit code of 2
  if any file was changed during formatting.

  This means you can now use Alejandra in your CI/CD
  to ensure your code complies the Alejandra style.

### Fixed

- Multiline strings are handled as utf-8 correctly, preventing panics
  on utf-8 whitespace like:

  ```nix
    ''
    foo
  \u{2002}bar
  ''
  ```

- All inputs and dependencies were updated to their latest version

## [0.5.0] - 2022-02-23

### Changed

- Pattern matching lambdas now always have the comma after the argument:

  ```diff
  -    depthLimit
  +    depthLimit,
      /*
        If this option is true, an error will be thrown, if a certain given depth is exceeded
        */
  -    ,
  ```

- Pattern matching lambdas now support inline comments:

  ```diff
  -  revision ? ""
  -  # Specify revision for the options
  +  revision ? "", # Specify revision for the options
  ```

- If-then-else expressions are indented only when necessary:

  ```diff
  -      then
  -        {
  -          crossDrv = overrideDerivation drv.crossDrv f;
  -          nativeDrv = overrideDerivation drv.nativeDrv f;
  -        }
  +      then {
  +        crossDrv = overrideDerivation drv.crossDrv f;
  +        nativeDrv = overrideDerivation drv.nativeDrv f;
  +      }
  ```

- All inputs and dependencies were updated to their latest version.

- A lot of code was refactored to improve maintainability.

## [0.4.0] - 2022-02-21

### Added

- A text user interface with a progress-bar
  and modern, colorful output (requires a tty).

  When no tty is available
  or in non-interactive environments like a CI/CD
  or when piping alejandra to other commands (`$ alejandra 2> file`, `$ alejandra | cat`)
  the old school program output will be used.

- A `--exclude` option to the CLI.

- Refactors to the codebase. We now comply with `clippy`, a Rust linter.

- A new structure to the codebase and link time optimizations.

  Binaries were reduced in size by 15%
  with respect to the previous release
  (even with the added features),
  performance was improved in the reference machine
  from 45 seconds to 35 while formatting Nixpkgs on a single core.

### Changed

- The old school program output is now less verbose.

  It prints only the path of files that were changed,
  and a summary of the number of errors and files changed during formatting.

### Removed

- The `--debug` flag in the CLI.

## [0.3.1] - 2022-02-20

### Added

- Prebuilt binaries for armv6l-linux, armv7l-linux, i686-linux.

### Changed

- Native aarch64-linux now use GNU libc instead of musl,
  this makes the binary run faster on multi-threaded hardware.

### Fixed

- All prebuilt binaries are now fully statically linked.
- An attempt to subtract with overflow in some scenarios of a `let-in` expression.

## [0.3.0] - 2022-02-18

### Changed

- Let-in expressions are now indented in the top-level of a file.
- Patterns avoid a new line after `@`:

  ```diff
  -        args @
  -        {
  +        args @ {
  ```

  ```diff
  -  }
  -  @ inp:
  +  } @ inp:
  ```

- Attribute sets no longer have spaces
  before the first element or after the last:

  ```diff
  - { b = 1; }
  + {b = 1;}
  ```

- Pattern matching lambdas no longer have spaces
  before the first or after the last element:

  ```diff
  - ({ ... }: _)
  + ({...}: _)
  ```

- Ellipsis is no longer count as an element when spreading pattern matching lambdas:

  ```diff
  -  {
  -    pkgs,
  -    ...
  -  }:
  +  {pkgs, ...}:
  ```

- Pattern matching lambdas now follow the equal sign:
  ```diff
  -  fnLocationRelative =
  -    {
  -      name,
  -      value,
  -    }:
  +  fnLocationRelative = {
  +    name,
  +    value,
  +  }:
  ```
- `with` expressions now indent the new scope and follow the equal sign:
  ```diff
  -    binPath =
  -      with pkgs;
  +    binPath = with pkgs;
  ```
- Nested lambdas are now not indented:

  ```diff
    # comment
    a:
  -   # comment
  -   b:
  -     _
  + # comment
  + b:
  +   _
  ```

- Brace-like elements after a pattern entry now follow the exclamation mark:

  ```diff
  -  rootPoolProperties ?
  -    {
  -      autoexpand = "on";
  -    },
  +  rootPoolProperties ? {
  +    autoexpand = "on";
  +  },
  ```

## [0.2.0] - 2022-02-17

### Added

- A `--version` flag to the CLI.
- Pre-built binaries for x86_64-linux and aarch64-linux.
- Support for inline comments on lists, attr-sets, and let-in expressions.

### Changed

- Made the logic of the `or-default` (`a or b`) node
  to be equal to the binary operator (`a $operator b`).
  This increases consistency across the same family of elements.
- Reduce 1 indentation level in `let-in` expressions,
  when the target expression is a parenthesis, attr-set, list, or string.
- String interpolations in multi-line strings
  now have a nice-looking indentation.

### Removed

- Users freedom to insert newlines
  before the `?` in pattern bindings (`a ? b`).

  Inserting a newline after the `?` is still possible.

  This increases consistency on where to break a long pattern binding.

- Space on empty containers (`[]`, `{}`).

### Fixed

- A bug in the current position counter
  caused a small percentage of multiline comments in Nixpkgs
  to be unaligned by one character.

## [0.1.0] - 2022-02-14

### Added

- Initial version
- A Changelog

## [0.0.0] - 2022-01-09

### Added

- The project :)

---

[unreleased]: https://github.com/kamadorueda/alejandra/compare/6.0.1...HEAD
[6.0.1]: https://github.com/kamadorueda/alejandra/compare/6.0.0...6.0.1
[6.0.0]: https://github.com/kamadorueda/alejandra/compare/5.0.0...6.0.0
[5.0.0]: https://github.com/kamadorueda/alejandra/compare/4.1.0...5.0.0
[4.1.0]: https://github.com/kamadorueda/alejandra/compare/4.0.0...4.1.0
[4.0.0]: https://github.com/kamadorueda/alejandra/compare/3.1.0...4.0.0
[3.1.0]: https://github.com/kamadorueda/alejandra/compare/3.0.0...3.1.0
[3.0.0]: https://github.com/kamadorueda/alejandra/compare/2.0.0...3.0.0
[2.0.0]: https://github.com/kamadorueda/alejandra/compare/1.5.0...2.0.0
[1.5.0]: https://github.com/kamadorueda/alejandra/compare/1.4.0...1.5.0
[1.4.0]: https://github.com/kamadorueda/alejandra/compare/1.3.0...1.4.0
[1.3.0]: https://github.com/kamadorueda/alejandra/compare/1.2.0...1.3.0
[1.2.0]: https://github.com/kamadorueda/alejandra/compare/1.1.0...1.2.0
[1.1.0]: https://github.com/kamadorueda/alejandra/compare/1.0.0...1.1.0
[1.0.0]: https://github.com/kamadorueda/alejandra/compare/0.7.0...1.0.0
[0.7.0]: https://github.com/kamadorueda/alejandra/compare/0.6.0...0.7.0
[0.6.0]: https://github.com/kamadorueda/alejandra/compare/0.5.0...0.6.0
[0.5.0]: https://github.com/kamadorueda/alejandra/compare/0.4.0...0.5.0
[0.4.0]: https://github.com/kamadorueda/alejandra/compare/0.3.1...0.4.0
[0.3.1]: https://github.com/kamadorueda/alejandra/compare/0.3.0...0.3.1
[0.3.0]: https://github.com/kamadorueda/alejandra/compare/0.2.0...0.3.0
[0.2.0]: https://github.com/kamadorueda/alejandra/compare/0.1.0...0.2.0
[0.1.0]: https://github.com/kamadorueda/alejandra/compare/0.0.0...0.1.0
[0.0.0]: https://github.com/kamadorueda/alejandra/compare/6adfbe8516bf6d9e896534e01118e1bc41f65425...0.0.0
