# Lint rules: measured confidence

How often a hit of each `alejandra lint` rule is a real problem,
measured on two bodies of code. `LINT.md` sets the bar at 95%.

**Several rules are below that bar in this review.**
See [Below the bar](#below-the-bar).
No rule code was changed for this report.

## Method

- Linter: the source of the commit that adds this report (version 6.1.0).
- nixpkgs: `3584e7fe41e00d8de92772dde2fd18ea69eb3696`, the revision of `flake.lock`.
  All tracked `.nix` files parse.
- Others: 35 public Nix repositories (home-manager, nix-darwin, Nix, nixvim,
  haskell.nix and more) at the revisions listed in
  `scripts/lint-confidence.sh`. 43 files do not parse.
- Hits under a `materialized/` directory (haskell.nix) are counted apart:
  a tool wrote those files and no header says so.
- A rule with at most 30 hits in a corpus had all of them reviewed.
  Otherwise a random sample of 30 was reviewed (seed 1).
  For `duplicate-list-element` in nixpkgs all 75 hits were reviewed.
- One reviewer read the code around each hit and asked:
  would a maintainer accept the patch that fixes it?
  No maintainer was asked, so this is a judgement.
  The depth of reading varied: for `deprecated-is-null` and test fixtures the
  line of the hit and the path were mostly enough, and for `useless-rec` the
  absence of a reference inside the set was not checked again for every hit.

Each reviewed hit is one of:

- **R**, real: the patch is worth it.
- **F**, false: the code is right as it is, or a tool wrote it.
- **T**, test fixture: the file contains the construct on purpose,
  to test Nix or a module system. The rule reads it correctly.

"Precision" is R / reviewed, so it counts T as not real.
"Low" is the lower bound of the 95% Wilson interval: with a small sample,
the true rate can be much lower than the precision seen.
Even with no error, a sample needs 73 hits for the bound to reach 95%,
so **a sample of 30 cannot show that a rule meets the bar** (30 of 30 gives 89%).
Where all hits of a corpus were reviewed, the precision is exact for that
corpus, and the bound says how far it may be from the rate on other code.

To get the counts and the samples:

```shell
scripts/lint-confidence.sh --clone-others DIR --sample 30
```

## Results

Hits:

| rule                   | nixpkgs | others | materialized |
| ---------------------- | ------: | -----: | -----------: |
| unused-binding         |     246 |     51 |            0 |
| unused-argument        |    1104 |    645 |        17331 |
| undefined-variable     |       0 |      8 |            0 |
| duplicate-attribute    |       0 |     10 |            0 |
| empty-let-in           |       1 |      1 |            0 |
| unquoted-uri           |       0 |     10 |            0 |
| legacy-let             |       0 |     18 |            0 |
| deprecated-to-path     |       2 |     13 |            0 |
| fetch-fake-hash        |       0 |      0 |            0 |
| fetch-weak-hash        |       0 |      2 |            0 |
| fetch-no-hash          |       1 |     16 |            0 |
| fetch-git-no-rev       |       0 |      0 |            0 |
| unused-with            |       0 |     38 |            0 |
| useless-rec            |       0 |     34 |         2956 |
| double-negation        |       0 |      3 |           58 |
| identical-operands     |       0 |      0 |            0 |
| deprecated-is-null     |      65 |     88 |            0 |
| recursive-binding      |       0 |      0 |            0 |
| duplicate-list-element |      75 |      5 |            0 |
| empty-inherit          |       0 |      0 |            0 |
| duplicate-argument     |       0 |      2 |            0 |
| non-bool-condition     |       0 |      0 |            0 |
| redundant-with         |       0 |      0 |            0 |
| overridden-attribute   |       0 |      4 |            0 |

Review (the `materialized` hits are not part of it).
Each cell is R/F/T, then precision and the low bound:

| rule                   | nixpkgs                           | others                 |
| ---------------------- | --------------------------------- | ---------------------- |
| unused-binding         | 30/0/0, 100% (low 89%)            | 24/0/6, 80% (low 63%)  |
| unused-argument        | 30/0/0, 100% (low 89%)            | 21/9/0, 70% (low 52%)  |
| undefined-variable     | no hits                           | 1/2/5, 1 of 8          |
| duplicate-attribute    | no hits                           | 0/0/10, 0 of 10        |
| empty-let-in           | 1/0/0, 1 of 1                     | 1/0/0, 1 of 1          |
| unquoted-uri           | no hits                           | 0/0/10, 0 of 10        |
| legacy-let             | no hits                           | 0/0/18, 0 of 18        |
| deprecated-to-path     | 2/0/0, 2 of 2                     | 5/0/8, 38% (low 18%)   |
| fetch-fake-hash        | no hits, not measured             | no hits, not measured  |
| fetch-weak-hash        | no hits                           | 0/0/2, 0 of 2          |
| fetch-no-hash          | 0/1/0, 0 of 1                     | 12/1/3, 75% (low 51%)  |
| fetch-git-no-rev       | no hits, not measured             | no hits, not measured  |
| unused-with            | no hits                           | 27/0/3, 90% (low 74%)  |
| useless-rec            | no hits                           | 21/4/5, 70% (low 52%)  |
| double-negation        | no hits                           | 0/3/0, 0 of 3          |
| identical-operands     | no hits, not measured             | no hits, not measured  |
| deprecated-is-null     | 30/0/0, 100% (low 89%)            | 30/0/0, 100% (low 89%) |
| recursive-binding      | no hits, not measured             | no hits, not measured  |
| duplicate-list-element | 63/12/0 (all hits), 84% (low 74%) | 2/1/2, 2 of 5          |
| empty-inherit          | no hits, not measured             | no hits, not measured  |
| duplicate-argument     | no hits                           | 0/0/2, 0 of 2          |
| non-bool-condition     | no hits, not measured             | no hits, not measured  |
| redundant-with         | no hits, not measured             | no hits, not measured  |
| overridden-attribute   | no hits                           | 0/0/4, 0 of 4          |

## Below the bar

### In code that is not a test

These have false results that a user can meet in a normal project.

**`duplicate-list-element`**: 63 of all 75 nixpkgs hits (84%).
The seeded sample of 30 alone gives 25 of 30. The 12 false ones:

- A list where the position or the count matters:
  `nixos/modules/services/hardware/thinkfan.nix:36` (the type of a tuple),
  `nixos/modules/services/mail/postfix.nix:280`
  (a separator above and below a table),
  `lib/tests/misc.nix:4901` and `lib/tests/modules/types-attrTag.nix:157`,
  `:168` (expected values).
- A test that imports or names something twice on purpose:
  `lib/tests/modules/merge-module-with-key.nix:33`, `:43`,
  `lib/tests/modules/freeform-deprecated-malicous.nix:23`.
- A list with a comment over each group, where each group is complete:
  `pkgs/by-name/re/renode-bin/package.nix:40`,
  `pkgs/by-name/re/renode/package.nix:51`,
  `pkgs/development/python-modules/ansible/default.nix:61`,
  `pkgs/development/compilers/mono/generic.nix:136`.
  These four are the most debatable. Counted as real, the result is 67 of 75
  (89%), still below the bar.

In the other repositories:
`input-output-hk/haskell.nix` `test/unit.nix:964` (`[ noRepo noRepo ]`,
an expected value).

**Generated files without a header** (`unused-argument`, `useless-rec`,
`double-negation`). haskell.nix commits Nix files that a tool generated, and
these files do not say that they are generated.

- `materialized/` has 17331 `unused-argument`, 2956 `useless-rec` and 58
  `double-negation` hits, in addition to the numbers above. If those are
  counted, most hits of these rules outside nixpkgs are in generated code.
- In the samples: 9 of 30 `unused-argument`, for example
  `test/with-packages/pkgs.nix/cabal-files/lens.nix:2` and
  `test/stack-simple/stack-simple.nix:1`; 4 of 30 `useless-rec`, for example
  `test/builder-haddock/test-haddock.nix:33`; and all 3 `double-negation`,
  `test/with-packages/pkgs.nix/cabal-files/lens.nix:76`, `:83`, `:94`.
- Without the generated files the samples had no false result for
  `unused-argument` (21 of 21) or `useless-rec` (21 of 21 that are not
  tests), and `double-negation` has no hit left to measure.

Some of the `unused-argument` results counted as real are in module
templates and examples (`cachix/devenv` `examples/` and `tests/`,
`hercules-ci/flake-parts` `examples/project-commands/flake.nix:18`), where the
header lists arguments for the reader. A maintainer may decline those, so 70%
may be generous for that corpus.

**`undefined-variable`**: two false results, both for the `scopedImport`
limitation that `LINT.md` describes:
`NixOS/nix` `tests/functional/lang/imported.nix:3` and `imported2.nix:1`.
The one real result is a missing argument,
`NixOS/nixos-hardware` `audio-gd/compass2.nix:3` (`lib`).

**`fetch-no-hash`**: two results are a deliberate download without a hash, for
when the caller has none, so there is no patch to make:
`pkgs/development/rocq-modules/mathcomp-word/default.nix:38` (nixpkgs) and
`input-output-hk/haskell.nix` `lib/stack-cache-generator.nix:169`.
The other 12 that are not tests are unpinned branch tarballs.

### Only because of test fixtures

For these, no false result was seen outside files that contain the construct
on purpose, mostly the language tests of `NixOS/nix`. The precision without T
is 100%, but often from very few hits, so **the bar is not shown**:

| rule                 | R / (R + F)       | note                                                                                 |
| -------------------- | ----------------- | ------------------------------------------------------------------------------------ |
| unused-binding       | 24 of 24 (others) |                                                                                      |
| unused-with          | 27 of 27          | for all 38 hits, `nix-instantiate --parse` still accepts the file without the `with` |
| deprecated-to-path   | 5 of 5 (others)   |                                                                                      |
| duplicate-attribute  | 0 of 0            | all 10 hits are `parse-fail` tests: nothing measured in real code                    |
| unquoted-uri         | 0 of 0            | all 10 are tests                                                                     |
| legacy-let           | 0 of 0            | all 18 are tests                                                                     |
| duplicate-argument   | 0 of 0            | both are `parse-fail` tests                                                          |
| overridden-attribute | 0 of 0            | all 4 are `eval-okay` tests                                                          |
| fetch-weak-hash      | 0 of 0            | both are `parse-okay` tests                                                          |

## Not shown either way

`unused-binding`, `unused-argument` and `deprecated-is-null` had no false
result in their nixpkgs samples (30 of 30 each), and `empty-let-in` none in
its 2 hits. Those samples are too small to prove 95%.

Seven rules have no hit in either corpus: `fetch-fake-hash`,
`fetch-git-no-rev`, `identical-operands`, `recursive-binding`,
`empty-inherit`, `non-bool-condition` and `redundant-with`.
They are not measured.
