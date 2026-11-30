# Multiplication inversed

[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/airvzxf/multiplication-inversed/badge)](https://scorecard.dev/viewer/?uri=github.com/airvzxf/multiplication-inversed)

Given a number `N`, find every pair `A × B = N` by undoing the multiplication
**digit by digit, starting from the units**: first the units of both factors,
then the tens, then the hundreds, and so on.

```text
$ multiplication-inversed factor 8633
89 × 97 = 8633
```

## How it works

A candidate at level `k` is the low `k` digits of both factors,
`A mod 10ᵏ` and `B mod 10ᵏ`, and it is valid when `A·B ≡ N (mod 10ᵏ)`.
The next level tries each new digit of `A` and solves the new digit of `B`.

The digit `k` of a product is not `a_k × b_k + carry`: it is the sum of every
cross product whose positions add up to `k` (`a1·b0 + a0·b1` for the tens,
`a2·b0 + a1·b1 + a0·b2` for the hundreds…). Each candidate therefore keeps a
generalized carry, `(N − A·B) / 10ᵏ`, which already holds all those cross
products. With it, every step only uses one digit of each factor:

```text
carry − da·B − db·A'  must end in 0
new carry = (carry − da·B − db·A') / 10
```

Branches are cut when the smallest possible `A` is above `√N`, or when the
smallest possible `A·B` is above `N`. At each node the program tests whether
`A` divides `N`, so a pair is found as soon as the smaller factor is complete.

The search works in any base from 2 to 36 and lists every pair, not only the
first one. The tests check it against trial division for every `N` below
20 000, for every base below 1 000, and for random `N` below one million.

## What it costs

The low digits never rule a candidate out. When `N` ends in 1, 3, 7 or 9,
every `A` ending in 1, 3, 7 or 9 has exactly one partner `B` that matches the
low digits of `N`, so level `k` keeps `4 · 10ᵏ⁻¹` candidates until the size
bounds start to cut:

```text
$ multiplication-inversed factor 100160063 --stats
10007 × 10009 = 100160063

Candidates per level (base 10):
  k =  1: 4
  k =  2: 40
  k =  3: 400
  k =  4: 2768      ← peak, about 0.28·√N
  k =  5: 3
Peak: 2768
Total: 3215
```

Two size bounds prune near half of the digits. The larger factor is never
below `⌈√N⌉`, so `B` is bounded from the first value of its residue class
from there, which cuts the widest level by about 30 %. And once
`A mod bᵏ + bᵏ > √N`, `A` has no value left but its residue: the node has
already tested it, and its subtree, which would only lift more digits of `B`,
is skipped.

The widest level still holds a fixed fraction of `√N` candidates, the same
order as the divisors that trial division tries when it skips even numbers
and multiples of 5. The search is trial division reached from the other end:
exponential in the number of digits, about ten times more work for every two
more digits.

Measured with `compare` (one run, release build, one thread) on semiprimes
`p·q` with `p` and `q` of similar size:

| N | digits | lifting nodes | trial divisions | lifting | trial division | Pollard rho |
|---|---:|---:|---:|---:|---:|---:|
| 1009 × 1013             | 7  | 329         | 405         | 17 µs   | 2.1 µs  | 2.8 µs  |
| 10007 × 10009           | 9  | 3 215       | 4 004       | 0.14 ms | 14 µs   | 4.0 µs  |
| 100003 × 100003         | 11 | 32 159      | 40 003      | 1.7 ms  | 0.33 ms | 40 µs   |
| 1000003 × 1000033       | 13 | 321 743     | 400 003     | 19 ms   | 4.0 ms  | 52 µs   |
| 10000019 × 11428591     | 15 | 3 730 397   | 4 000 009   | 0.19 s  | 38 ms   | 0.31 ms |
| 1000000007 × 1142857171 | 19 | 373 026 349 | 400 000 004 | 22 s    | 4.0 s   | 2.6 ms  |

The lifting search visits slightly fewer nodes than trial division makes
divisions, but each node costs about six times more than a division (about
58 ns against 10 ns), and it lists every pair instead of stopping at the
first factor. `factor` spreads the nodes over every core: the 19-digit row
takes 4.9 s on 8 threads. Pollard's rho grows like `N^¼` and leaves both far
behind.

The same growth sets the limit of every search: at ten times more work for
every two more digits, a 39-digit `N` near 2^128 would take thousands of years
for lifting and for trial division alike. `factor`, `compare` and `bases` warn
when `N` is above 2^64, where `compare` also leaves out Pollard's rho.

The base changes only the constant, not the growth: the widest level is about
`0.6–0.7 · φ(b)/b · √N`, so base 30 (8 of 30 residues kept) is the cheapest
of the common ones and bases 2, 3 and 16 the most expensive.

## Usage

### Prebuilt binaries

Each [release](https://github.com/airvzxf/multiplication-inversed/releases/latest)
has an archive for Linux and macOS (x86_64 and aarch64) and for Windows
(x86_64), each with a `.sha256` file:

```sh
V=v0.4.3
T=x86_64-unknown-linux-gnu   # or aarch64-unknown-linux-gnu,
                             # x86_64-apple-darwin, aarch64-apple-darwin
A=multiplication-inversed-$V-$T.tar.gz
U=https://github.com/airvzxf/multiplication-inversed/releases/download/$V
curl -LO "$U/$A" -LO "$U/$A.sha256"
sha256sum -c "$A.sha256"     # macOS: shasum -a 256 -c "$A.sha256"
tar xzf "$A"
B=./multiplication-inversed-$V-$T/multiplication-inversed
```

From v0.4.1 on, each release also carries a signed build attestation,
which proves that the archive was built by this repository's release
workflow from the tag. Check it with the [GitHub CLI](https://cli.github.com/):

```sh
R=airvzxf/multiplication-inversed
gh attestation verify "$A" --repo "$R" \
  --cert-identity "https://github.com/$R/.github/workflows/release.yml@refs/tags/$V"
```

On Windows, take `multiplication-inversed-$V-x86_64-pc-windows-msvc.zip`
and check it with `Get-FileHash` in PowerShell against the `.sha256` file.

- **macOS**: the binaries are not signed, so Gatekeeper blocks the first
  run. Remove the quarantine flag after you check the hash:
  `xattr -d com.apple.quarantine "$B"`.
- **Windows**: the console shows `×` correctly. Redirected output (a file
  or a pipe) is UTF-8, so a program that reads it with a code page that is
  not UTF-8, such as a PowerShell pipe, may show `×` wrongly; run
  `chcp 65001` first.

### From source

```sh
cd src/multiplication-inversed
cargo build --release
B=target/release/multiplication-inversed

$B factor 720                   # every pair of 720
$B factor 100160063 --stats     # candidates per level
$B factor 1000 --base 7         # the same search in base 7
$B factor 100160063 --jobs 1    # on one thread (default: every core)
$B factor 1142857179142857177 --progress  # nodes and subtrees done, every second
$B compare 1000036000099        # lifting vs trial division vs Pollard's rho
$B bases 1000036000099          # cost in bases 2, 3, 6, 10, 16 and 30
$B tree 8633 --csv              # factors.dot and factors.csv (search tree)
$B tree 8633 --target-only      # only the path to the factors
dot -Tsvg factors.dot -o factors.svg
```

`factor` splits the search into subtrees and walks them on every core of
the machine (`--jobs` sets the number of threads). The pairs and the
`--stats` counts are the same on any number of threads. `compare` and
`bases` run on one thread by default, so the times compare with the
single-thread trial division and rho; `--jobs` speeds up only the lifting
search there.

`--progress` prints on stderr, every second, the nodes visited and the
subtrees walked out of all of them (a single line rewritten in place on a
terminal). Subtrees differ a lot in size, so the count tells how many are
left, not how long they will take. The pairs and the counts do not change.

`N` goes up to `2¹²⁸ − 1` (the search runs on 64-bit words while `N` fits
in them, and on 128-bit words above). The cost still grows like `√N`, so a
full search above `2⁶⁴` needs at least about `2³²` nodes. The tree is built
with a node limit (`--max-nodes`, 2 000 by default) because it grows like
`√N`.

## Development

```sh
cargo test                     # unit, CLI and trial-division oracle tests
cargo clippy --all-targets -- -D warnings
cargo deny check               # advisories and licenses of the dependencies
cargo bench --bench factor     # criterion: lifting, trial division, rho
cd fuzz && cargo +nightly fuzz run lifting   # or `tree`; needs cargo-fuzz
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for the hooks and CI, [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) for how we treat each other, and [CHANGELOG.md](CHANGELOG.md) for the release history.

## License

Copyright (C) 2024–2026 Israel Alberto Roldan Vega

This program is free software: you can redistribute it and/or modify it
under the terms of the GNU Affero General Public License as published by
the Free Software Foundation, either version 3 of the License, or (at your
option) any later version.

This program is distributed in the hope that it will be useful, but
WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY
or FITNESS FOR A PARTICULAR PURPOSE. See the [GNU Affero General Public
License](LICENSE) for more details.
