# Alejandra lint

`alejandra lint` finds problems in Nix code.

```shell
alejandra lint .                 # Look for problems
alejandra lint --fix .           # Fix the ones that have a fix
alejandra lint --format github . # Annotations for GitHub Actions
alejandra lint --format json .   # For other tools
alejandra lint --format sarif .  # SARIF 2.1.0, for GitHub code scanning
alejandra lint --list-rules
```

It exits with status code 0 if it finds nothing, 2 if it finds problems,
and 1 if it fails (for example, a file that does not parse).

## Philosophy

**A rule is in Alejandra only if it is a real problem at least 95% of the time.**
We prefer few rules that are worth your attention to many rules that make noise.

- There is nothing to configure, as in the formatter.
  A rule that is too noisy is fixed or removed, not turned off.
- A rule is not a matter of taste.
  Style is the job of the formatter, so there is no rule about parentheses,
  naming or the order of things.
- A fix never changes what the code does.
  If a fix may change it, the rule has no fix.
- Alejandra does not evaluate Nix.
  It reads the code, so it finds problems that are visible in the code.
  Unknown names, for example, are found, but the type of a variable or of a call
  is not known.
- Rules about nixpkgs conventions are not in Alejandra.

Every rule was run on all of nixpkgs (more than 56 thousand files, in 2 seconds).
For each rule that finds many things, 200 results were checked by hand
(see "How the rules were checked").

## Rules

### `unused-binding`

A name that a `let` defines (or `inherit`s) and nothing reads.

```nix
let
  a = 1; # unused-binding
  b = 2;
in
b
```

Has a fix: it removes the definition.
A name that starts with `_` is not reported.
A name is not reported when:

- its value is `throw "..."` or `abort "..."` (a trap on purpose),
- a comment mentions it (often the code that uses it is commented out),
- its name has "debug" in it, or a comment that says "debug" is in the same block of definitions (a blank line ends the block),
- the file says in its first comments that a tool generated it.

### `unused-argument`

A name of a function pattern (`{ a, ... }:`), or a `@name`, that nothing reads.

```nix
{ lib, pkgs, ... }: # pkgs is unused
lib.id 1
```

Has a fix: it removes the name, only in patterns with `...`.
A name that starts with `_` is not reported.

Not reported:

- Patterns without `...`. They accept exactly their names and callers
  pass these names, so removing one can break a caller,
  and often the pattern is an interface (a callback, a test).
- Arguments of the form `x:` (`final: prev:`, `finalAttrs:`, `name: value:`).
  They are named to document the callback, and many are unused on purpose.
- The names of a pattern with `@args`, when `args` is read.
  The names are read through `args`.
- Optional arguments (`{ a ? 1, ... }:`). Callers set them on purpose.
- Names mentioned in a comment, and generated files (as in `unused-binding`).

### `undefined-variable`

A name that nothing defines.
Nix defines `builtins`, `true`, `map`, `throw` and some more without `builtins.`.

```nix
{ pkgs, ... }: lib.id 1 # lib is not defined
```

No fix. Not reported inside a `with` (the name may come from the `with`),
and where Nix computes names (`let ${name} = 1; in ...`).

Limitation: a file that is loaded with `builtins.scopedImport` can use names that
the loader defines. Alejandra cannot know, so it reports them.
Silence the rule in such a file with a pragma (see below).

### `duplicate-attribute`

An attribute defined twice, which is an error in Nix.

```nix
{
  a = 1;
  a = 2; # duplicate-attribute
}
```

No fix. Nix merges sets that are written as `{ ... }`,
so `{ a = { x = 1; }; a = { y = 2; }; }` and `{ a.b = 1; a.c = 2; }` are fine.

### `empty-let-in`

`let in x`, which is just `x`.

Has a fix, unless a comment would be lost.

### `unquoted-uri`

A URL without quotes, like `http://example.com`.
This syntax is deprecated and Nix can refuse it.

Has a fix: it puts the URL in a string.

### `legacy-let`

`let { body = ...; }`, the old form of `let ... in`. No fix.

### `deprecated-to-path`

`builtins.toPath`. The Nix manual says it is deprecated. No fix.

### `unused-with`

A `with` that none of the names of its body can come from.

```nix
{ lib, ... }:
with lib; # unused-with
{ a = 1; }
```

Has a fix: it removes the `with`, unless a comment would be lost.
Nix looks for a name in `let`, functions and globals before it looks in a
`with`, so a `with` is used only by the names that nothing else defines.
`with pkgs; [ ]` (an empty list or set, a place that waits for a first element)
and generated files are not reported.

### `useless-rec`

A `rec { }` set where no attribute reads another one.

```nix
stdenv.mkDerivation rec { # useless-rec
  pname = "a";
  version = "1";
}
```

Has a fix: it removes `rec`. `rec` makes the code harder to read and allows an
infinite recursion later, so it is better to write it when it is needed.
Not reported: sets with names that are computed (`${x} = 1;`), sets with
`__overrides`, and a set that Nix merges with other definitions of the same
attribute.

### `duplicate-list-element`

A name that is written twice in a list.

```nix
[ pkgs.git pkgs.curl pkgs.git ] # the second pkgs.git
```

No fix. It is reported when exactly one name is repeated, and only twice.
A list where more names are repeated (colors, a table) is data, where
a repeated name can be on purpose, and a list with strings is often the
arguments of a command, so those are not reported. `true`, `false` and `null`
are not names.

### `deprecated-is-null`

`isNull x` and `builtins.isNull x`. The Nix manual says that the function is
deprecated: write `x == null`. No fix. Not reported when the file defines
`isNull` itself.

### `double-negation`

`!!x` (and `!(!x)`) is `x`. No fix.

### `identical-operands`

`a && a`, `a || a` and `a -> a`, with a name or a selection of names
on both sides. One of the two is a mistake. No fix.

### `recursive-binding`

`a = a;` in a `let` or a `rec` set. It reads itself, which is an infinite
recursion. No fix. In a set without `rec` the right side is the `a` of the
outside, so it is fine.

### `empty-inherit`

`inherit;` and `inherit (x);`. They have no names, so they define nothing.

Has a fix: it removes the statement, unless a comment is next to it.
It is usually what is left after someone removed the last name.

### `duplicate-argument`

A function that has the same argument name twice, as in `{ a, a }:`,
`a@{ a }:` or `{ a, ... }@a:`. Nix refuses it with
"duplicate formal function argument".

No fix. The rule finds the error before Nix does, for example in a file that
nobody evaluates yet. `a: a:` is fine for Nix (the inner `a` hides the outer one), so it is not
reported.

### `non-bool-condition`

A string, number, path, list, set or function that is written where Nix needs
a boolean: the condition of `if` and `assert`, and the operands of `!`, `&&`,
`||` and `->`.

```nix
if "false" then 1 else 2 # non-bool-condition: a string is always an error
```

No fix. Nix stops with a type error every time it reads such a condition.
The usual mistake is a string from an option (`"false"`) or a number (`1`).
Only what is written in the code is reported: Alejandra does not know the type
of a variable or of a call.

### `redundant-with`

A `with` that is the whole body of another `with` with the same names:
`with lib; with lib; x`.

Has a fix: it removes the inner `with`, unless a comment would be lost.
Both give Nix the same attributes, so the inner one adds nothing.
Only a name or a selection of names (`lib`, `pkgs.lib`) is compared, and
only when nothing is between the two `with`.
`with a; [ (with a; x) ]` is not reported.

### `overridden-attribute`

An attribute of a set that is written on the left of `//`, and that the set
on the right of `//` defines again.

```nix
{ a = 1; b = 2; } // { a = 3; } # a = 1 is never used
```

No fix. `//` does not merge: the right side replaces `a` whole
(`{ a.x = 1; } // { a.y = 2; }` has no `a.x`).
It is reported only when both sides are sets that are written in the code
(or a chain of `//` of them), and not when the left set is `rec`, because its
other attributes can read the old `a`. The attribute is dead code, and often
the author wanted to keep both values.

### `unapplied-function-in-list`

A function and its argument that are two elements of a list, because the
parentheses are missing.

```nix
[
  fetchpatch # unapplied-function-in-list: write (fetchpatch { ... })
  {
    url = "https://example.com/a.patch";
    hash = "sha256-...";
  }
]
```

No fix. A list of functions is fine, so a name is reported only when what
follows it is its argument:

- `import` or `callPackage` before a path,
- a fetcher (`fetchpatch`, `fetchurl`, `fetchFromGitHub` and similar) before a
  set with `url`, `hash`, `owner` or other attributes of a fetcher,
- `lib.optionals cond [ ... ]` and `lib.optional stdenv.isLinux x`
  (also `optionals` and `optional` with `with lib;`),
- `map (x: ...) list`,
- `toString` before a number or a selection (`cfg.port`), in a list with
  strings, such as the arguments of a command.

Only the first one of each list is reported.

### `invalid-interpolation`

A number, boolean, `null`, list, function or set that is written in `${}`,
where Nix cannot turn it into a string.

```nix
"port ${8080}" # invalid-interpolation: write "port ${toString 8080}"
```

No fix. A set with `outPath` or `__toString` is fine.
`{ ${null} = 1; }` is fine too (Nix skips the attribute).

### `invalid-operand`

An operator applied to a written value that has the wrong type.

```nix
"port " + 8080 # invalid-operand: cannot add a number to a string
[ "a" ] + [ "b" ] # invalid-operand: lists are joined with ++
options // [ ] # invalid-operand: // needs sets
```

No fix. Nix stops with a type error every time it evaluates such an operator.
It checks `+`, `-`, `*`, `/`, `//`, `++`, `<`, `<=`, `>` and `>=`
(`!`, `&&`, `||` and `->` are `non-bool-condition`).
Only what is written in the code is reported: Alejandra does not know the type
of a variable or of a call.

### Security rules

These rules look at downloads (fetchers). They do not evaluate Nix, so they
only see what is written in the code: a hash that is a variable is never
reported. `alejandra lint` finds patterns, it is not a security audit.
The fetchers are `fetchurl`, `fetchzip`, `fetchgit`, `fetchhg`, `fetchsvn`,
`fetchpatch`, `fetchpatch2`, `fetchFromGitHub`, `fetchFromGitLab`,
`fetchFromGitea`, `fetchFromBitbucket`, `fetchFromSourcehut`,
`fetchFromGitiles`, `fetchTarball` and `fetchGit`, called with a set that is
written in the code (`fetchurl { ... }`, `pkgs.fetchurl { ... }`).
They use names of nixpkgs, so these rules are the only ones that do.
None has a fix.

### `fetch-fake-hash`

The `hash`, `sha256`, `sha512`, `sha1`, `md5` or `outputHash` of a fetcher is a
placeholder: `lib.fakeHash`, `lib.fakeSha256` (and `fakeSha512`, `fakeSha1`,
`fakeMd5`), `""`, or a hash that is all zeros (`"0000..."`, `"sha256-AAAA...="`).
The download is not pinned (and the build fails until someone puts the real hash).

```nix
fetchFromGitHub {
  owner = "o";
  repo = "r";
  rev = "v1";
  hash = lib.fakeHash; # fetch-fake-hash
}
```

### `fetch-weak-hash`

A fetcher that is pinned with `md5` or `sha1`: `md5 = "..."`, `sha1 = "..."`,
`hash = "md5-..."` or `hash = "sha1-..."`. Collisions are practical for these,
so they do not protect against an upstream that changes the file.
Use `sha256` or `sha512`. An empty `md5 = ""` is `fetch-fake-hash`.

### `fetch-no-hash`

`builtins.fetchurl` or `builtins.fetchTarball` (or `fetchTarball` alone, when
the file does not define that name) called with a string, or with a set that
has no `sha256`. The download is not checked, and what you get changes when
the upstream changes. A call where the argument is a variable or `a // b` is
not reported. `fetchurl` alone is the function of nixpkgs, not the builtin, and
is not reported.

### `fetch-git-no-rev`

`builtins.fetchGit` (or `fetchGit` alone, when the file does not define that
name) of a remote repository (`url` is a string that is not a path, a `file:`
URL or a name that uses `${}`) without `rev`. Nix takes whatever the remote has at
that moment. A call with a variable as argument is not reported.

### Security rules that were not added

- A fetcher with an `http://` URL (`fetch-insecure-url`). In nixpkgs it found
  116 places. They all have a hash, so a changed file is rejected, and most of
  them are old sites where `https` may not exist. Alejandra cannot know that, so
  most results would not be worth a patch, and the rule was removed.

## Silencing a rule

Write `# alejandra: ignore rule-name` on the line before the problem,
or at the end of its line. Several rules go separated by commas.

```nix
# alejandra: ignore undefined-variable
range 1 5
```

## `alejandra lint --fix`

`--fix` applies all fixes and then looks again,
because a fix can make another problem visible
(removing the last name of a `let` leaves `let in`).
After each round it checks that the code still parses,
and it does not apply a fix that breaks the code.

We tested `--fix` on nixpkgs: it changed 857 files and the derivations
of 7534 packages and of a NixOS system (5352 derivations) stayed the same.
The only derivations that changed are those that contain the source of
nixpkgs itself.

## Use in CI

GitHub Actions:

```yaml
- run: alejandra lint --format github .
```

Pre-commit: use the hook `alejandra-lint-system`
(it needs `alejandra` in the `PATH`).

## Commands

The commands are clap subcommands: `fmt`, `lint`, `check` and `lsp`.
`alejandra [OPTIONS] [PATHS]` with no command is the same as
`alejandra fmt [OPTIONS] [PATHS]`. To format a file or directory named
like a command, write `./lint`.

## `alejandra check`

`alejandra check [OPTIONS] [PATHS]` runs `alejandra fmt --check` and
`alejandra lint` on the same files, one after the other.
It is the one command for CI.
It does not change files. Use `alejandra` and `alejandra lint --fix` to fix them.
Options: `-e/--exclude`, `--no-gitignore`, `-c/--config` (for the format check),
`-t/--threads` and `-q`.
Exit code: 0 if all is clean, 1 if there was an error, 2 if a file requires
formatting or there is a lint problem (the same code as `--check`).

## How the rules were checked

For each rule, we ran it on nixpkgs and read what it found.
We also compared the unused-name rules with
[deadnix](https://github.com/astro/deadnix): 3143 of the 3148 results that
we had first were also in deadnix.
Because "a real problem" is a judgement, we asked a person
who knows nixpkgs to decide, for 200 random results of each rule with many results,
if a maintainer would accept the patch that fixes it.
Each time we found a kind of result that was not a real problem,
we changed the rule so that it is not reported.
In the last round (200 results each, read by two readers),
`unused-argument` had 197 or 198 real problems and `unused-binding` had about 195.
We then removed the kinds of false result that we found (debug helpers, arguments with a default).
The security rules find nothing in nixpkgs, apart from one
`fetchTarball` without `sha256` (`pkgs/development/rocq-modules/mathcomp-word`),
because its CI refuses those patterns, so they are tested with small examples
only (`src/alejandra_lint/tests/cases/`).
Known limits: files that use `scopedImport` can show false `undefined-variable` results,
and boilerplate that a tool writes without a header comment can show unused names.
Use `# alejandra: ignore rule-name` for those.

`unapplied-function-in-list` and `invalid-operand` found three places in
nixpkgs, and all are errors in Nix: a `fetchpatch` without parentheses in
`imgui`, and two lists joined with `+` in the `networkd` module.
`invalid-interpolation` finds nothing there.

## Editor support

`alejandra lsp` starts a Language Server Protocol server on stdin and
stdout. It shows the problems of `alejandra lint` as warnings while you type
(the source is `alejandra` and the code is the rule name), offers the fixes as
quick fixes, and formats the file with the default Alejandra style.
`# alejandra: ignore` comments work as in the command line.

Neovim:

```lua
vim.lsp.start({
  name = "alejandra",
  cmd = { "alejandra", "lsp" },
  root_dir = vim.fn.getcwd(),
})
```

Put it in a `FileType nix` autocommand to start it for Nix files.

VS Code: use any extension that runs a generic language server, such as
"Generic LSP Client", with the command `alejandra` and the argument `lsp` for
the `nix` language.
