# Multiplication inversed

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
low digits of `N`, so level `k` keeps `4 · 10ᵏ⁻¹` candidates:

```text
$ multiplication-inversed factor 100160063 --stats
10007 × 10009 = 100160063
  k = 1: 4
  k = 2: 40
  k = 3: 400
  k = 4: 4000      ← peak, about 0.4·√N
  k = 5: 1310
  k = 6: 202
  k = 7: 27
  k = 8: 2
```

Only the size bounds prune, and they only start near half of the digits. The
widest level holds about `0.4·√N` candidates, which is the number of divisors
that trial division tries when it skips even numbers and multiples of 5.
The search is trial division reached from the other end: exponential in the
number of digits, about ten times more work for every two more digits.

Measured with `compare` (one run, release build) on semiprimes `p·q` with
`p` and `q` of similar size:

| N | digits | lifting nodes | trial divisions | lifting | trial division | Pollard rho |
|---|---:|---:|---:|---:|---:|---:|
| 1009 × 1013             | 7  | 595         | 405         | 60 µs   | 1.7 µs | 2.4 µs |
| 10007 × 10009           | 9  | 5 985       | 4 004       | 1.2 ms  | 14 µs  | 5.1 µs |
| 100003 × 100003         | 11 | 60 487      | 40 003      | 8.2 ms  | 0.37 ms | 41 µs |
| 1000003 × 1000033       | 13 | 602 564     | 400 003     | 92 ms   | 5 ms   | 63 µs  |
| 10000019 × 11428591     | 15 | 6 216 903   | 4 000 009   | 0.85 s  | 38 ms  | 0.34 ms |
| 1000000007 × 1142857171 | 19 | 621 808 772 | 400 000 004 | 172 s   | 12 s   | 7.5 ms |

The lifting search visits about 1.5 times as many nodes as trial division
makes divisions, and each node costs more than a division. Pollard's rho grows
like `N^¼` and leaves both far behind.

The base changes only the constant, not the growth: the widest level is about
`φ(b)/b · √N`, so base 30 (8 of 30 residues kept) is the cheapest of the
common ones and base 2 or 16 (1 of 2) the most expensive.

## Usage

```sh
cd src/multiplication-inversed
cargo build --release
B=target/release/multiplication-inversed

$B factor 720                   # every pair of 720
$B factor 100160063 --stats     # candidates per level
$B factor 1000 --base 7         # the same search in base 7
$B compare 1000036000099        # lifting vs trial division vs Pollard's rho
$B bases 1000036000099          # cost in bases 2, 3, 6, 10, 16 and 30
$B tree 8633 --csv              # factors.dot and factors.csv (search tree)
$B tree 8633 --target-only      # only the path to the factors
dot -Tsvg factors.dot -o factors.svg
```

`N` goes up to `2⁶⁴ − 1`. The tree is built with a node limit
(`--max-nodes`, 2 000 by default) because it grows like `√N`.

## Development

```sh
cargo test                     # unit, CLI and trial-division oracle tests
cargo clippy --all-targets -- -D warnings
cargo deny check               # advisories and licenses of the dependencies
cargo bench --bench factor     # criterion: lifting, trial division, rho
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for the hooks and CI, and [CHANGELOG.md](CHANGELOG.md) for the release history.
