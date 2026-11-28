//! Inverse multiplication, digit by digit, starting from the units.
//!
//! Given `N`, we look for every pair `A × B = N` (with `2 ≤ A ≤ B`) by fixing
//! the digits of both factors from the least significant one upwards, in any
//! base `b`.
//!
//! # Why the state is a pair of residues and not a pair of digits
//!
//! The digit `k` of a product is **not** `a_k × b_k + carry`. It is the sum of
//! every cross product whose positions add up to `k`:
//!
//! ```text
//! units:     a0·b0
//! tens:      a1·b0 + a0·b1             + carry
//! hundreds:  a2·b0 + a1·b1 + a0·b2     + carry
//! ```
//!
//! Keeping the whole low part of each factor, `A mod bᵏ` and `B mod bᵏ`, makes
//! every carry and cross product implicit: a candidate is valid at level `k`
//! exactly when `A·B ≡ N (mod bᵏ)`.
//!
//! # Extending one level
//!
//! From a valid `(A, B)` at level `k` (modulus `m = bᵏ`), we try every new
//! digit `da` for `A` and solve the new digit `db` for `B`:
//!
//! ```text
//! A' = A + da·m,  B' = B + db·m
//! A'·B' ≡ N (mod m·b)   ⇔   (A' mod b)·db ≡ (N − A'·B)/m (mod b)
//! ```
//!
//! When the last digit of `A` is coprime with the base there is exactly one
//! `db` for each `da`. This is why the low digits never rule anything out:
//! every `A` survives with its own unique partner `B`.
//!
//! # Pruning
//!
//! The true factor that has residue `r` modulo `m` is at least
//! `r` (or `r + m` when `r < 2`, because a factor is never 0 or 1). A branch is
//! dropped when:
//!
//! * the lower bound of `A` is above `√N` (we only list pairs with `A ≤ B`), or
//! * the product of both lower bounds is above `N`.
//!
//! The larger factor is never below `⌈√N⌉`, so the lower bound of `B` is the
//! first value of its residue class from `⌈√N⌉` up, not the residue itself.
//!
//! A node also stops when `A` has no value left but its residue: when
//! `a + bᵏ > √N`, the only possible `A` is `a`, and the divisibility test at
//! that node has already decided it.
//!
//! # The carry
//!
//! Each candidate also keeps `carry = (N − A·B) / bᵏ`, which is exact. It is
//! the carry of school multiplication generalized: it already holds every
//! cross product of the fixed digits. With it, the next digit only needs
//! small numbers:
//!
//! ```text
//! (A'·B' − N) ≡ 0 (mod bᵏ⁺¹)   ⇔   carry − da·B − db·A' ≡ 0 (mod b)
//! new carry = (carry − da·B − db·A') / b
//! ```
//!
//! At every node we test `N mod A == 0`: once `A` holds all the digits of the
//! smaller factor, the pair is found without lifting the rest of `B`.

use std::collections::BTreeSet;
use std::fmt;

/// Smallest supported base.
pub const MIN_BASE: u32 = 2;
/// Largest supported base.
pub const MAX_BASE: u32 = 36;

/// Errors raised by invalid input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiftError {
    /// `N` must be at least 2.
    NumberTooSmall(u64),
    /// The base must be in `MIN_BASE..=MAX_BASE`.
    InvalidBase(u32),
}

impl fmt::Display for LiftError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NumberTooSmall(n) => write!(f, "the number must be at least 2, got {n}"),
            Self::InvalidBase(b) => {
                write!(
                    f,
                    "the base must be between {MIN_BASE} and {MAX_BASE}, got {b}"
                )
            }
        }
    }
}

impl std::error::Error for LiftError {}

/// A node of the search: the low `level` digits of both factors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Candidate {
    /// `A mod base^level`.
    pub a: u128,
    /// `B mod base^level`.
    pub b: u128,
    /// How many low digits are fixed.
    pub level: u32,
    /// `base^level`.
    pub modulus: u128,
    /// The generalized carry `(N − A·B) / base^level`.
    ///
    /// `A·B ≡ N (mod base^level)` makes it exact. It holds what the cross
    /// products of the fixed digits push into the digits not fixed yet.
    pub carry: i128,
}

/// How many candidates the search visited.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LiftStats {
    /// `per_level[k - 1]` is the number of candidates with `k` digits fixed.
    pub per_level: Vec<u64>,
    /// Every candidate visited, the root excluded.
    pub total_nodes: u64,
}

impl LiftStats {
    /// The widest level of the search.
    #[must_use]
    pub fn peak(&self) -> u64 {
        self.per_level.iter().copied().max().unwrap_or(0)
    }

    fn record(&mut self, level: u32) {
        if level == 0 {
            return;
        }
        let index: usize = level as usize - 1;
        if self.per_level.len() <= index {
            self.per_level.resize(index + 1, 0);
        }
        self.per_level[index] += 1;
        self.total_nodes += 1;
    }
}

/// The factor pairs found and the cost of finding them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiftResult {
    /// Every pair `(A, B)` with `2 ≤ A ≤ B` and `A·B = N`, sorted by `A`.
    pub pairs: Vec<(u64, u64)>,
    /// Search statistics.
    pub stats: LiftStats,
}

/// The digit-lifting search for one number in one base.
#[derive(Debug, Clone)]
pub struct Lifter {
    number: u64,
    radix: u32,
    n: u128,
    base: u128,
    sqrt_n: u128,
    /// `⌈√N⌉`: the larger factor `B` is never below it.
    ceil_sqrt_n: u128,
    max_level: u32,
    /// `solutions[a0 * base + r]` lists every `db` with `a0·db ≡ r (mod base)`.
    solutions: Vec<Vec<u128>>,
}

impl Lifter {
    /// Prepares the search for `n` in `base`.
    ///
    /// # Errors
    ///
    /// [`LiftError::NumberTooSmall`] if `n < 2`, and [`LiftError::InvalidBase`]
    /// if `base` is outside `MIN_BASE..=MAX_BASE`.
    pub fn new(n: u64, base: u32) -> Result<Self, LiftError> {
        if n < 2 {
            return Err(LiftError::NumberTooSmall(n));
        }
        if !(MIN_BASE..=MAX_BASE).contains(&base) {
            return Err(LiftError::InvalidBase(base));
        }
        Ok(Self {
            number: n,
            radix: base,
            n: u128::from(n),
            base: u128::from(base),
            sqrt_n: u128::from(n.isqrt()),
            ceil_sqrt_n: u128::from(ceil_sqrt(n)),
            max_level: digit_count(n, base),
            solutions: solution_table(base),
        })
    }

    /// The root of the search: no digit fixed yet, so the carry is `N`.
    #[must_use]
    pub fn root(&self) -> Candidate {
        Candidate {
            a: 0,
            b: 0,
            level: 0,
            modulus: 1,
            carry: signed(self.n),
        }
    }

    /// The number being factored.
    #[must_use]
    pub fn number(&self) -> u64 {
        self.number
    }

    /// The base used for the digits.
    #[must_use]
    pub fn base(&self) -> u32 {
        self.radix
    }

    /// The valid candidates one level below `node`, after pruning.
    #[must_use]
    pub fn children(&self, node: &Candidate) -> Vec<Candidate> {
        let mut out: Vec<Candidate> = Vec::new();
        self.push_children(node, &mut out);
        out
    }

    /// Appends the valid candidates one level below `node` to `out`.
    pub fn push_children(&self, node: &Candidate, out: &mut Vec<Candidate>) {
        if node.level >= self.max_level || self.a_is_determined(node) {
            return;
        }
        let m: u128 = node.modulus;
        let next_m: u128 = m * self.base;
        let base: i128 = signed(self.base);

        for da in 0..self.base {
            let a: u128 = node.a + da * m;
            let lower_a: u128 = lower_bound(a, next_m);
            if lower_a > self.sqrt_n {
                if a >= 2 {
                    // From here on lower_a == a, and larger digits only make it bigger.
                    break;
                }
                // a is 0 or 1: its bound is a + next_m, but the next digit may still fit.
                continue;
            }
            // (N − A'·B')/m = carry − da·B − db·A', and it must end in 0.
            // |carry| ≤ N + √N and da·B < base·N: everything fits in i128.
            let partial: i128 = node.carry - signed(da * node.b);
            let r: u128 = partial.rem_euclid(base) as u128;
            let a0: u128 = a % self.base;

            for &db in &self.solutions[(a0 * self.base + r) as usize] {
                if node.carry == 0 && da == 0 && db == 0 {
                    // A·B = N already: a leading zero on both only repeats this node.
                    continue;
                }
                let b: u128 = node.b + db * m;
                if lower_a * self.lower_b(b, next_m) > self.n {
                    continue;
                }
                let shifted: i128 = partial - signed(db * a);
                debug_assert_eq!(shifted.rem_euclid(base), 0);
                out.push(Candidate {
                    a,
                    b,
                    level: node.level + 1,
                    modulus: next_m,
                    carry: shifted / base,
                });
            }
        }
    }

    /// Whether `A` has no value left but `node.a` itself.
    ///
    /// Every larger value with the same residue is at least `a + modulus`.
    /// When that is above `√N`, `completed_pair` has already tested the only
    /// possible `A`, and lifting more digits of `B` would only repeat it.
    fn a_is_determined(&self, node: &Candidate) -> bool {
        node.a >= 2 && node.a + node.modulus > self.sqrt_n
    }

    /// The smallest `B` with residue `r` modulo `m`.
    ///
    /// `A ≤ B` and `A·B = N` put `B` at `⌈√N⌉` or above, so the bound is the
    /// first value of the residue class from there.
    fn lower_b(&self, r: u128, m: u128) -> u128 {
        let floor: u128 = self.ceil_sqrt_n.max(2);
        if r >= floor {
            r
        } else {
            r + (floor - r).div_ceil(m) * m
        }
    }

    /// The factor pair completed by this node, if its `A` divides `N`.
    #[must_use]
    pub fn completed_pair(&self, node: &Candidate) -> Option<(u64, u64)> {
        // An `A` too large for a u64 is larger than N, so it cannot divide it.
        let a: u64 = u64::try_from(node.a).ok()?;
        if a >= 2 && u128::from(a) <= self.sqrt_n && self.number.is_multiple_of(a) {
            Some((a, self.number / a))
        } else {
            None
        }
    }

    /// Runs the whole search with a depth-first walk.
    ///
    /// Memory stays proportional to `base × digits`, not to the width of the
    /// widest level.
    #[must_use]
    pub fn run(&self) -> LiftResult {
        let mut pairs: BTreeSet<(u64, u64)> = BTreeSet::new();
        let mut stats: LiftStats = LiftStats::default();
        let mut stack: Vec<Candidate> = vec![self.root()];

        while let Some(node) = stack.pop() {
            stats.record(node.level);
            if let Some(pair) = self.completed_pair(&node) {
                pairs.insert(pair);
            }
            self.push_children(&node, &mut stack);
        }

        LiftResult {
            pairs: pairs.into_iter().collect(),
            stats,
        }
    }
}

/// Every factor pair of `n`, searched digit by digit in `base`.
///
/// # Errors
///
/// The same as [`Lifter::new`]: `n < 2` or a base outside
/// `MIN_BASE..=MAX_BASE`.
pub fn factor_pairs(n: u64, base: u32) -> Result<LiftResult, LiftError> {
    Ok(Lifter::new(n, base)?.run())
}

/// Converts a value to `i128` for the carry arithmetic.
///
/// `N` comes from a `u64` and every value converted here is below
/// `base · base^digits(N) ≤ 36 · 36 · N < 2^75`, far from `2^127`.
#[inline]
fn signed(value: u128) -> i128 {
    debug_assert!(i128::try_from(value).is_ok(), "{value} overflows i128");
    value.cast_signed()
}

/// For each `(a0, r)`, every digit `db` with `a0·db ≡ r (mod base)`.
///
/// When `a0` is coprime with the base the list has exactly one digit.
fn solution_table(base: u32) -> Vec<Vec<u128>> {
    let base: u128 = u128::from(base);
    let mut table: Vec<Vec<u128>> = vec![Vec::new(); (base * base) as usize];
    for a0 in 0..base {
        for db in 0..base {
            table[(a0 * base + (a0 * db) % base) as usize].push(db);
        }
    }
    table
}

/// The smallest value a factor (≥ 2) can take when its residue is `r` modulo `m`.
fn lower_bound(r: u128, m: u128) -> u128 {
    if r >= 2 { r } else { r + m }
}

/// `⌈√n⌉`.
fn ceil_sqrt(n: u64) -> u64 {
    let root: u64 = n.isqrt();
    if root * root == n { root } else { root + 1 }
}

/// How many digits `n` has in `base`.
#[must_use]
pub fn digit_count(mut n: u64, base: u32) -> u32 {
    let base: u64 = u64::from(base);
    let mut count: u32 = 1;
    while n >= base {
        n /= base;
        count += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(n: u64) -> Vec<(u64, u64)> {
        factor_pairs(n, 10).unwrap().pairs
    }

    #[test]
    fn finds_semiprime_factors() {
        assert_eq!(pairs(221), vec![(13, 17)]);
        assert_eq!(pairs(8633), vec![(89, 97)]);
        assert_eq!(pairs(100_160_063), vec![(10_007, 10_009)]);
    }

    #[test]
    fn primes_have_no_pairs() {
        for p in [2, 3, 5, 7, 13, 19, 97, 7919, 1_000_003] {
            assert!(pairs(p).is_empty(), "{p} is prime");
        }
    }

    #[test]
    fn no_false_positive_for_13() {
        // The old reconstruction returned 3×71, 7×59 and 9×57 here.
        assert!(pairs(13).is_empty(), "13 is prime");
    }

    #[test]
    fn lists_every_pair_of_a_composite() {
        assert_eq!(pairs(12), vec![(2, 6), (3, 4)]);
        assert_eq!(pairs(100), vec![(2, 50), (4, 25), (5, 20), (10, 10)]);
        assert_eq!(pairs(256), vec![(2, 128), (4, 64), (8, 32), (16, 16)]);
    }

    #[test]
    fn handles_factors_of_the_base() {
        assert_eq!(pairs(10), vec![(2, 5)]);
        assert_eq!(pairs(1_000), factor_pairs(1_000, 7).unwrap().pairs);
    }

    #[test]
    fn same_result_in_every_base() {
        let expected: Vec<(u64, u64)> = pairs(720);
        for base in MIN_BASE..=MAX_BASE {
            assert_eq!(
                factor_pairs(720, base).unwrap().pairs,
                expected,
                "base {base}"
            );
        }
    }

    #[test]
    fn largest_u64_semiprime_fits() {
        // 4294967291 and 4294967279 are the two largest primes below 2^32.
        let n: u64 = 4_294_967_291 * 4_294_967_279;
        let lifter: Lifter = Lifter::new(n, 10).unwrap();
        // Only check that the first levels work without overflow.
        let first: Vec<Candidate> = lifter.children(&lifter.root());
        assert!(!first.is_empty(), "the root has no children");
        for c in &first {
            assert!(!lifter.children(c).is_empty(), "{c:?} has no children");
        }
    }

    #[test]
    fn first_levels_keep_every_coprime_residue() {
        // With N coprime to 10, every A coprime to 10 has one partner B:
        // 4 candidates with 1 digit, 40 with 2 digits, 400 with 3 digits.
        let lifter: Lifter = Lifter::new(100_160_063, 10).unwrap();
        let level1: Vec<Candidate> = lifter.children(&lifter.root());
        assert_eq!(level1.len(), 4);
        let level2: Vec<Candidate> = level1.iter().flat_map(|c| lifter.children(c)).collect();
        assert_eq!(level2.len(), 40);
        let level3: Vec<Candidate> = level2.iter().flat_map(|c| lifter.children(c)).collect();
        assert_eq!(level3.len(), 400);
        for c in &level3 {
            assert_eq!((c.a * c.b) % 1_000, 100_160_063 % 1_000);
            assert_eq!(
                c.carry,
                (100_160_063 - i128::try_from(c.a * c.b).unwrap()) / 1_000
            );
        }
    }

    #[test]
    fn rejects_invalid_input() {
        assert_eq!(
            factor_pairs(1, 10).unwrap_err(),
            LiftError::NumberTooSmall(1)
        );
        assert_eq!(
            factor_pairs(0, 10).unwrap_err(),
            LiftError::NumberTooSmall(0)
        );
        assert_eq!(factor_pairs(10, 1).unwrap_err(), LiftError::InvalidBase(1));
        assert_eq!(
            factor_pairs(10, 37).unwrap_err(),
            LiftError::InvalidBase(37)
        );
    }

    #[test]
    fn solution_table_is_unique_for_coprime_digits() {
        let table: Vec<Vec<u128>> = solution_table(10);
        for a0 in [1, 3, 7, 9] {
            for r in 0..10 {
                assert_eq!(table[a0 * 10 + r].len(), 1, "a0 = {a0}, r = {r}");
            }
        }
        // 5·db ends in 0 or 5 only: five digits each.
        assert_eq!(table[5 * 10].len(), 5);
        assert!(table[5 * 10 + 1].is_empty(), "5·db never ends in 1");
    }

    #[test]
    fn determined_factor_stops_the_search() {
        // √N ≈ 10008: with 5 digits fixed, A is already decided, so no node
        // goes past level 5 (before this cut, levels 6 to 8 lifted B only).
        let result: LiftResult = factor_pairs(100_160_063, 10).unwrap();
        assert_eq!(result.pairs, vec![(10_007, 10_009)]);
        assert_eq!(result.stats.per_level, vec![4, 40, 400, 2768, 3]);
    }

    #[test]
    fn lower_bound_of_b_starts_at_the_square_root() {
        let lifter: Lifter = Lifter::new(100, 10).unwrap();
        // ⌈√100⌉ = 10: residue 3 mod 10 starts at 13, residue 0 at 10.
        assert_eq!(lifter.lower_b(3, 10), 13);
        assert_eq!(lifter.lower_b(0, 10), 10);
        assert_eq!(lifter.lower_b(42, 100), 42);
        // ⌈√2⌉ = 2, and a factor is never 0 or 1.
        let small: Lifter = Lifter::new(2, 10).unwrap();
        assert_eq!(small.lower_b(1, 10), 11);
        assert_eq!(small.lower_b(2, 10), 2);
    }

    #[test]
    fn ceil_sqrt_works() {
        assert_eq!(ceil_sqrt(2), 2);
        assert_eq!(ceil_sqrt(4), 2);
        assert_eq!(ceil_sqrt(5), 3);
        // 10007² < N < 10008² = N + 1.
        assert_eq!(ceil_sqrt(100_160_063), 10_008);
        assert_eq!(ceil_sqrt(u64::MAX), 1 << 32);
    }

    #[test]
    fn digit_count_works() {
        assert_eq!(digit_count(0, 10), 1);
        assert_eq!(digit_count(9, 10), 1);
        assert_eq!(digit_count(10, 10), 2);
        assert_eq!(digit_count(255, 2), 8);
        assert_eq!(digit_count(u64::MAX, 10), 20);
    }

    #[test]
    fn carry_arithmetic_stays_exact_for_the_largest_number() {
        // u64::MAX in base 36 has the largest products the carry arithmetic
        // sees; `signed` checks in debug builds that each one fits in i128.
        let lifter: Lifter = Lifter::new(u64::MAX, 36).unwrap();
        let n: i128 = i128::from(u64::MAX);
        let mut level: Vec<Candidate> = vec![lifter.root()];
        for _ in 0..3 {
            level = level.iter().flat_map(|c| lifter.children(c)).collect();
            assert!(!level.is_empty(), "a level of the search is empty");
            for c in &level {
                let product: i128 = i128::try_from(c.a * c.b).unwrap();
                let modulus: i128 = i128::try_from(c.modulus).unwrap();
                assert_eq!(n - product, c.carry * modulus);
            }
        }
        assert_eq!(lifter.number(), u64::MAX);
        assert_eq!(lifter.base(), 36);
    }
}
