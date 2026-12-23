# Benchmarks

Wall time on all of nixpkgs: 45938 `.nix` files. Lower is better.

Reproduce with [`scripts/benchmark.sh`](../scripts/benchmark.sh), which
needs git, nix, cargo and Linux, and takes more than an hour.

## Formatting

| Tool        |     `--check` (s) |      In-place (s) | Files rewritten |
| ----------- | ----------------: | ----------------: | --------------: |
| alejandra   | **10.2** &pm; 0.9 | **12.0** &pm; 0.3 |           45262 |
| nixfmt      |     37.5 &pm; 0.4 |     38.7 &pm; 1.5 |               0 |
| nixpkgs-fmt |     40.8 &pm; 0.8 |     40.7 &pm; 0.5 |           43082 |

These tools have different styles. nixpkgs is formatted with nixfmt, so
nixfmt has nothing to rewrite, while the other two rewrite most files: the
in-place column does not compare equal amounts of writing.

One file, `hackage-packages.nix` (16 MB), takes a large share of each time.
Running more processes does not split a single file.

## Linting

| Tool                         |    All files (s) | Without `hackage-packages.nix` (s) |
| ---------------------------- | ---------------: | ---------------------------------: |
| alejandra lint               | **2.5** &pm; 0.2 |                   **2.1** &pm; 0.0 |
| deadnix                      |     4.2 &pm; 0.1 |                       3.8 &pm; 0.2 |
| statix, one process          |    12.7 &pm; 0.3 |                      12.2 &pm; 0.1 |
| statix, one process per file |    36.5 &pm; 1.8 |                                  - |

The three linters have different rules, so they report different problems. The
times do not say which one finds more, or with fewer false positives.

## Method

- Every tool reads the same files: a copy of the tracked `.nix` files of
  nixpkgs [`3584e7f`](https://github.com/NixOS/nixpkgs/tree/3584e7fe41e00d8de92772dde2fd18ea69eb3696),
  the revision in `flake.lock`, with no configuration files. Output is
  discarded.
- 4 CPUs (Intel Xeon at 2.30 GHz), 16 GiB of RAM, Linux 6.18.
- alejandra 6.1.0 (commit `b1c0003` plus the change that makes lint linear in
  the size of a set, `cargo build --release`, rustc 1.97.0),
  nixfmt 1.5.0, nixpkgs-fmt 1.3.0, statix 0.6.0-unstable-2026-11-20,
  deadnix 1.3.2, all but alejandra from that nixpkgs.
- hyperfine 2.0.0: mean &pm; standard deviation of 5 runs, after 1 warmup run,
  so the files are in the page cache. In-place runs start from a fresh copy.
- The machine is a shared virtual machine. Each group of commands started when
  the 1 minute load average was below 3, but other jobs could run during a
  group. Runs on other days gave times up to 40% different. Compare tools
  within a table, and do not read much into small differences.

### Commands

alejandra uses its own threads, by default one per physical CPU (4 here):

```sh
alejandra --check .
alejandra .
alejandra lint .
```

The other tools run on one CPU, so `xargs` starts 4 of them at a time, on the
list of files sorted from largest to smallest:

```sh
xargs -0 -P 4 -n 8 nixfmt --check < files       # without --check in-place
xargs -0 -P 4 -n 8 nixpkgs-fmt --check < files  # without --check in-place
xargs -0 -P 4 -n 8 deadnix --fail < files
xargs -0 -P 4 -n 1 statix check -o errfmt < files
statix check -o errfmt .
```

statix takes only one path, and was faster as one process than as one process
per file.
