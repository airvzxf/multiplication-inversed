# Changelog

All notable changes to this project are documented in this file.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- A `Fuzz` workflow runs two cargo-fuzz targets on every pull request, every
  push to `main` and, for longer, once a week: the lifting search (serial and
  parallel) against trial division, and building and exporting a search tree.
- Property tests check the parallel search against the serial one, the
  search tree against trial division, `is_prime` against trial division and
  that `pollard_rho` returns a proper divisor.

## [0.4.3] - 2026-11-29

### Added

- `factor --progress` shows on stderr, every second, how many nodes the
  search has visited and how many subtrees it has walked. The library has
  `Lifter::run_with_progress` and `Progress` for the same counters.
- A `CodeQL` workflow scans the Rust code and the workflows on every pull
  request, every push to `main` and once a week, and a `Scorecard` workflow
  rates the project's security practices with OpenSSF Scorecard. Both send
  their results to the repository's code scanning alerts.

### Changed

- The release workflow grants write permissions only to its build job; the
  rest of the workflow reads.

### Fixed

- `factor` and `bases` warn when `N` is above 2^64, as `compare` already
  did: the lifting search takes about √N steps there and may not finish.

## [0.4.2] - 2026-11-28

### Fixed

- `tree` marked as completed every node whose `A` divides `N`, even when
  its `B` residue did not match `N / A` or its `A` only gained a leading
  zero. Now only the node that completes a pair is green in the DOT, is a
  completed row in the CSV, and is kept by `--target-only`.
- Pollard's rho in `compare` no longer overflows when `N` is above 2^63:
  the step `x² + c mod N` adds in 128 bits.
- `tree` reports an error when the DOT file cannot be written to the end
  (a full disk, for example), instead of saying it was written.
- `tree --target-only` on a number with no pair (a prime) keeps the root
  instead of an empty graph.
- `tree --max-nodes 0` is rejected: the tree needs at least its root.
- `compare` warns when `N` is above 2^64, where lifting and trial division
  take about √N steps and may not finish; the README states the limit.
- The documentation of `Lifter::run` gives its worst-case memory as
  `base² × digits`, not `base × digits`.

### Changed

- Only builds of a release tag get a build attestation, no longer the test
  builds of a pull request. The README command checks the workflow and the
  tag with `--cert-identity`.

## [0.4.1] - 2026-11-28

### Added

- `SECURITY.md`: report vulnerabilities privately through GitHub. Issue
  forms for bugs and feature requests, and a pull request template.
- `CODE_OF_CONDUCT.md`: the Contributor Covenant 2.1, with an e-mail
  address for reports.
- Release archives carry a signed build attestation; check it with
  `gh attestation verify <archive> --repo airvzxf/multiplication-inversed`.

### Changed

- The workflows pin each GitHub Action to a commit SHA instead of a tag.

## [0.4.0] - 2026-11-28

### Added

- `compare` and `bases` take `--jobs` to run the lifting search on several
  threads. They still run on one thread by default, so the times compare
  with the single-thread trial division and Pollard's rho; `compare` prints
  a note when the lifting ran on more threads.

### Changed

- The project is now free software under the GNU Affero General Public
  License, version 3 or later (`AGPL-3.0-or-later`), instead of a
  proprietary license. `Cargo.toml` declares the SPDX identifier, and
  contributions are welcome under the same terms.
- The `Bench` workflow compares each run with the previous one and shows
  the change in the job summary.
- CI has a `Coverage` job that writes the test coverage to the job summary
  (informative, no threshold).
- The README explains how to install a prebuilt binary from a release.

### Fixed

- The CLI no longer panics when its output is closed early, as in
  `factor 720 | head -1`: it stops writing and exits with status 0.
- The release workflow packages only the documents a tag has, so v0.2.0
  (which has no `CHANGELOG.md`) now has prebuilt binaries too.

## [0.3.0] - 2026-11-27

### Added

- Parallel search: `Lifter::run_parallel(jobs)` expands the first levels,
  then walks the subtrees on `jobs` threads; `available_jobs()` gives the
  number of cores. `factor --jobs N` sets the threads and uses every core by
  default. The pairs and the statistics are the same as those of the
  sequential search (`1000003 × 1000033`: 16.4 ms on 1 thread, 8.5 ms on 2,
  5.1 ms on 4, 4.0 ms on 8).
- Each GitHub release carries prebuilt binaries for Linux (x86_64,
  aarch64), macOS (x86_64, aarch64) and Windows (x86_64), with SHA-256 sums.
- A `Bench` workflow runs the benchmarks on demand and once a week, and
  keeps the criterion reports as an artifact.
- The CLI test of `factor --stats` checks every level count, the peak and
  the total.

### Changed

- **Breaking:** `N` can now be any `u128` (up to `2¹²⁸ − 1`). `Lifter::new`,
  `factor_pairs`, `digit_count`, `LiftError::NumberTooSmall`, the pairs of
  `LiftResult` and `SearchTree`, and the `baseline` helpers
  `all_factor_pairs` and `trial_division` take and return `u128`.
  `Candidate::carry` is now `u128`, since it is never negative. The search
  still runs on `u64` when `N` fits, at the same speed.
- `compare` prints `-` for Pollard's rho when `N ≥ 2⁶⁴`; it stays a `u64`
  method.
- The cost table in the README is measured again with this version.

### Performance

- Each node costs about 2.3 times less: the search runs on `u64` when `N`
  fits, the carry is kept unsigned (pruning keeps `A·B ≤ N`), only the units
  digits of `A` and `B` enter the digit equation, the table of digit
  solutions is one flat array, and `N mod A` is tested only when `A` gets a
  new digit. The nodes visited and the results are the same
  (`1000003 × 1000033`: 39.6 ms → 16.7 ms).

## [0.2.2] - 2026-11-27

### Performance

- The larger factor is bounded from `⌈√N⌉` within its residue class, and a
  branch stops as soon as its smaller factor has no value left but its
  residue. The search visits about 47 % fewer nodes and runs about twice as
  fast (`10007 × 10009`: 3 215 nodes instead of 5 985, peak 2 768 instead
  of 4 000). The results are the same.

## [0.2.1] - 2026-11-27

### Added

- CI workflow: format, clippy, tests, benchmark build and an MSRV check on
  every push to `main` and every pull request.
- Dependabot updates for Cargo dependencies and GitHub Actions.
- `rust-version = "1.88"` in `Cargo.toml`.
- This changelog.
- End-to-end tests of the command-line interface (`tests/cli.rs`) and more
  tests of the DOT and CSV export.
- CI builds the documentation with warnings denied, and a `Dependencies`
  job runs `cargo deny check` (`deny.toml`) on every push, every pull request
  and once a week.

### Changed

- `CONTRIBUTING.md` follows the proprietary license and documents the
  checks, hooks and CI.
- Integer conversions are explicit: `try_from` where a value only fits by an
  invariant, and a checked helper for the carry arithmetic, with a test at
  `N = u64::MAX`.
- Public functions that only compute a value are `#[must_use]`, and the ones
  that return `Result` document their errors.
- The code passes `clippy::pedantic`, which `Cargo.toml` now enables, so CI
  rejects new pedantic warnings.

## [0.2.0] - 2026-11-27

### Added

- Digit-lifting factor search in bases 2–36: each digit of `A·B` is solved
  with the carry from all lower digit products, and every result is checked
  with `A·B == N`.
- Size pruning of branches whose partial factors cannot reach `N`.
- `compare`, `bases` and `tree` commands, with DOT/CSV export of the search
  tree.
- Trial-division oracle tests and a criterion benchmark.

### Changed

- The software is proprietary (all rights reserved); the crate license
  points at the repository `LICENSE`.
- `Cargo.lock` is committed.

### Removed

- The graph model of 0.1.0, which modelled digit k as `a_k·b_k + carry` and
  reported false factors (for `n = 13`: `3×71`, `7×59`, `9×57`).

### Performance

- The search visits about `0.4·√N` nodes, the same order as trial division.
  On a 19-digit semiprime: lifting 172 s, trial division 12 s, Pollard rho
  7.5 ms.

## 0.1.0

- First graph-based version (not tagged).

[Unreleased]: https://github.com/airvzxf/multiplication-inversed/compare/v0.4.3...HEAD
[0.4.3]: https://github.com/airvzxf/multiplication-inversed/compare/v0.4.2...v0.4.3
[0.4.2]: https://github.com/airvzxf/multiplication-inversed/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/airvzxf/multiplication-inversed/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/airvzxf/multiplication-inversed/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/airvzxf/multiplication-inversed/compare/v0.2.2...v0.3.0
[0.2.2]: https://github.com/airvzxf/multiplication-inversed/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/airvzxf/multiplication-inversed/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/airvzxf/multiplication-inversed/releases/tag/v0.2.0
