# Contributing to Inversed Multiplication

This is free software under the GNU Affero General Public License,
version 3 or any later version (see [LICENSE](LICENSE)). Issues and pull
requests are welcome. By opening a pull request you agree that your
contribution is licensed under the same terms (`AGPL-3.0-or-later`).
Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Toolchain

The crate lives in `src/multiplication-inversed` and needs Rust 1.88 or
newer (`rust-version` in `Cargo.toml`). Commit `Cargo.lock` together with
any dependency change: CI builds with `--locked`.

## Checks

Run these from `src/multiplication-inversed` before opening a pull request:

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
cargo bench --no-run --locked
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked
cargo deny check               # needs `cargo install cargo-deny`
```

`cargo deny` reads `deny.toml`: it rejects dependencies with a known
vulnerability, a license outside the allowed list, or a source other than
crates.io.

## Pre-commit hooks

The repository ships a [pre-commit](https://pre-commit.com/) configuration
(`.pre-commit-config.yaml`) with two hooks:

- **cargo fmt** formats the staged Rust files and stages the result.
- **cargo test** runs the test suite and stops the commit if a test fails.

Install the tool (`pip install pre-commit`, `brew install pre-commit` or
`sudo pacman -S pre-commit`), then enable the hooks once from the
repository root:

```sh
pre-commit install
```

## Continuous integration

`.github/workflows/ci.yml` runs on every push to `main`, on every pull
request and once a week:

- **Format and clippy:** `cargo fmt --check`, clippy (including
  `clippy::pedantic`) and the documentation build, with warnings denied.
- **Test:** unit, CLI, oracle and doc tests, plus a build of the benchmark.
- **MSRV:** `cargo check` with the minimum supported Rust version.
- **Dependencies:** `cargo deny check` (advisories, licenses, bans, sources).
- **Coverage:** the tests under `cargo llvm-cov`; the line, function and
  region totals go to the job summary. Informative: it never fails CI.

The weekly run catches new security advisories against the current
dependencies.

`.github/workflows/bench.yml` runs `cargo bench` on demand (`gh workflow run
bench.yml`) and once a week. It writes the mean times, and the change since
the previous run (taken from that run's artifact), to the job summary, and keeps
the criterion reports as the `criterion` artifact. Shared runners
are noisy: compare runs with each other, not with local numbers.

`.github/workflows/release.yml` runs when a GitHub release is published. It
checks that the tag is `v` plus the crate version, builds the binary for
Linux, macOS and Windows, and attaches the archives, their SHA-256 sums and
a signed build attestation to the release. Run it by hand to rebuild the
assets of a release:

```sh
gh workflow run release.yml --ref vX.Y.Z -f tag=vX.Y.Z
```

`--ref` runs the workflow from the tag, so the attestation names the tag
and the README's `gh attestation verify --cert-identity` command accepts
it; from `main`, it would name `refs/heads/main`. A pull request that
changes the workflow runs the build without uploading or signing.

`main` is protected: changes land through pull requests with a linear
history, and the checks must pass before a merge.

Dependabot (`.github/dependabot.yml`) opens weekly pull requests for Cargo
dependencies and GitHub Actions. The workflows pin every action to a commit
SHA, with the version in a comment (`@<sha> # v7.0.1`); Dependabot updates
both. `dtolnay/rust-toolchain` has no releases, so it is pinned to a commit
of its `master` branch and takes the toolchain from `with: toolchain:`;
Dependabot does not update it, so move that SHA by hand now and then.

## Changelog

Add every user-visible change under `Unreleased` in
[CHANGELOG.md](CHANGELOG.md).
