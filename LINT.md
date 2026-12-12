# Alejandra lint

`alejandra lint` finds problems in Nix code.

```shell
alejandra lint .                 # Look for problems
alejandra lint --fix .           # Fix the ones that have a fix
alejandra lint --format github . # Annotations for GitHub Actions
alejandra lint --format json .   # For other tools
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
  Unknown names, for example, are found, but type errors are not.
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
Known limits: files that use `scopedImport` can show false `undefined-variable` results,
and boilerplate that a tool writes without a header comment can show unused names.
Use `# alejandra: ignore rule-name` for those.
