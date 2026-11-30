// SPDX-License-Identifier: AGPL-3.0-or-later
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

use std::fmt;
use std::num::NonZeroUsize;
use std::ops::{Add, Div, Mul, Rem, Sub};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::thread;

/// Smallest supported base.
pub const MIN_BASE: u32 = 2;
/// Largest supported base.
pub const MAX_BASE: u32 = 36;

/// Errors raised by invalid input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiftError {
    /// `N` must be at least 2.
    NumberTooSmall(u128),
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
    /// `A·B ≡ N (mod base^level)` makes it exact, and pruning keeps `A·B ≤ N`,
    /// so it is never negative. It holds what the cross products of the fixed
    /// digits push into the digits not fixed yet.
    pub carry: u128,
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
        self.record_many(level, 1);
    }

    /// Counts `count` candidates with `level` digits fixed.
    fn record_many(&mut self, level: u32, count: u64) {
        if level == 0 || count == 0 {
            return;
        }
        let index: usize = level as usize - 1;
        if self.per_level.len() <= index {
            self.per_level.resize(index + 1, 0);
        }
        self.per_level[index] += count;
        self.total_nodes += count;
    }

    /// Adds the counts of `other` to these.
    fn merge(&mut self, other: &Self) {
        if self.per_level.len() < other.per_level.len() {
            self.per_level.resize(other.per_level.len(), 0);
        }
        for (total, count) in self.per_level.iter_mut().zip(&other.per_level) {
            *total += count;
        }
        self.total_nodes += other.total_nodes;
    }
}

/// The factor pairs found and the cost of finding them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiftResult {
    /// Every pair `(A, B)` with `2 ≤ A ≤ B` and `A·B = N`, sorted by `A`.
    pub pairs: Vec<(u128, u128)>,
    /// Search statistics.
    pub stats: LiftStats,
}

/// The digit-lifting search for one number in one base.
#[derive(Debug, Clone)]
pub struct Lifter {
    number: u128,
    radix: u32,
    sqrt_n: u128,
    /// `⌈√N⌉`: the larger factor `B` is never below it.
    ceil_sqrt_n: u128,
    max_level: u32,
    table: SolutionTable,
}

impl Lifter {
    /// Prepares the search for `n` in `base`.
    ///
    /// # Errors
    ///
    /// [`LiftError::NumberTooSmall`] if `n < 2`, and [`LiftError::InvalidBase`]
    /// if `base` is outside `MIN_BASE..=MAX_BASE`.
    pub fn new(n: u128, base: u32) -> Result<Self, LiftError> {
        if n < 2 {
            return Err(LiftError::NumberTooSmall(n));
        }
        if !(MIN_BASE..=MAX_BASE).contains(&base) {
            return Err(LiftError::InvalidBase(base));
        }
        Ok(Self {
            number: n,
            radix: base,
            sqrt_n: n.isqrt(),
            ceil_sqrt_n: ceil_sqrt(n),
            max_level: digit_count(n, base),
            table: SolutionTable::new(base),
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
            carry: self.number,
        }
    }

    /// The number being factored.
    #[must_use]
    pub fn number(&self) -> u128 {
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
    ///
    /// `node` must come from [`Lifter::root`] or from the children of a node
    /// of this search.
    pub fn push_children(&self, node: &Candidate, out: &mut Vec<Candidate>) {
        let search: Search<'_, u128> = self.search();
        let mut children: Vec<Node<u128>> = Vec::new();
        search.expand::<false>(
            &search.node_of(node),
            &mut children,
            &mut Vec::new(),
            &mut LiftStats::default(),
        );
        out.extend(children.iter().map(Node::candidate));
    }

    /// The factor pair completed by this node.
    ///
    /// That is when its `A` divides `N`, its `B` is `N / A` modulo
    /// `base^level`, and the digit fixed last made `A` new (not a leading
    /// zero added to an `A` seen at the level above).
    #[must_use]
    pub fn completed_pair(&self, node: &Candidate) -> Option<(u128, u128)> {
        let a: u128 = node.a;
        let fresh: bool = node.level > 0 && a >= node.modulus / u128::from(self.base());
        if fresh
            && a >= 2
            && a <= self.sqrt_n
            && self.number.is_multiple_of(a)
            && node.b == (self.number / a) % node.modulus
        {
            Some((a, self.number / a))
        } else {
            None
        }
    }

    /// Runs the whole search with a depth-first walk.
    ///
    /// Memory stays proportional to `base² × digits` at worst, not to the
    /// width of the widest level. The search runs on `u64` when `N` fits in it, which is
    /// faster, and on `u128` otherwise.
    #[must_use]
    pub fn run(&self) -> LiftResult {
        self.run_parallel(1)
    }

    /// Runs the whole search on `jobs` threads.
    ///
    /// The first levels are expanded on the calling thread until there are
    /// enough subtrees to share, then every thread walks whole subtrees, depth
    /// first, taking the next one when it finishes. The pairs and the
    /// statistics are the same as those of [`Lifter::run`] for any `jobs`;
    /// `0` and `1` both run on the calling thread only.
    #[must_use]
    pub fn run_parallel(&self, jobs: usize) -> LiftResult {
        self.run_inner(jobs, None)
    }

    /// Runs the whole search on `jobs` threads, like
    /// [`Lifter::run_parallel`], and keeps `progress` up to date while it
    /// runs. The result is the same as without `progress`.
    #[must_use]
    pub fn run_with_progress(&self, jobs: usize, progress: &Progress) -> LiftResult {
        self.run_inner(jobs, Some(progress))
    }

    fn run_inner(&self, jobs: usize, progress: Option<&Progress>) -> LiftResult {
        let (pairs, stats): (Vec<(u128, u128)>, LiftStats) = if u64::try_from(self.number).is_ok() {
            self.search::<u64>().run(jobs, progress)
        } else {
            self.search::<u128>().run(jobs, progress)
        };
        LiftResult { pairs, stats }
    }

    fn search<W: Word>(&self) -> Search<'_, W> {
        let ceil: W = W::from_u128(self.ceil_sqrt_n);
        let two: W = W::from_u32(2);
        let b_floor: W = if ceil > two { ceil } else { two };
        let base: W = W::from_u32(self.radix);
        // For each level k, b_floor = q·bᵏ + rem: store (q·bᵏ, rem).
        let mut b_floor_split: Vec<(W, W)> = Vec::with_capacity(self.max_level as usize + 1);
        let mut modulus: Option<W> = Some(W::from_u32(1));
        for _ in 0..=self.max_level {
            b_floor_split.push(match modulus {
                Some(m) => (b_floor / m * m, b_floor % m),
                // bᵏ is above every value of this width, so above b_floor.
                None => (W::ZERO, b_floor),
            });
            modulus = modulus.and_then(|m| m.checked_mul(base));
        }
        Search {
            n: W::from_u128(self.number),
            base: W::from_u32(self.radix),
            radix: self.radix,
            sqrt_n: W::from_u128(self.sqrt_n),
            exact_n: (self.number < 1 << f64::MANTISSA_DIGITS)
                .then(|| W::from_u128(self.number).to_f64()),
            base_f64: f64::from(self.radix),
            b_floor_split,
            max_level: self.max_level,
            table: &self.table,
        }
    }
}

/// How far a running search has gone, read from another thread.
///
/// The search splits the tree into subtrees and updates these counters as it
/// walks them, every few thousand nodes, so a reader sees values a little
/// behind the real ones. Subtrees differ a lot in size: their count tells how
/// many are left, not how much time.
#[derive(Debug, Default)]
pub struct Progress {
    nodes: AtomicU64,
    subtrees: AtomicUsize,
    subtrees_done: AtomicUsize,
}

impl Progress {
    /// Candidates visited so far, the root excluded.
    #[must_use]
    pub fn nodes(&self) -> u64 {
        self.nodes.load(Ordering::Relaxed)
    }

    /// The subtrees the search split the tree into, or 0 before the split.
    #[must_use]
    pub fn subtrees(&self) -> usize {
        self.subtrees.load(Ordering::Relaxed)
    }

    /// The subtrees whose walk has ended.
    #[must_use]
    pub fn subtrees_done(&self) -> usize {
        self.subtrees_done.load(Ordering::Relaxed)
    }

    fn add_nodes(&self, count: u64) {
        if count > 0 {
            self.nodes.fetch_add(count, Ordering::Relaxed);
        }
    }
}

/// The number of threads the machine can run at once, or 1 if unknown.
#[must_use]
pub fn available_jobs() -> usize {
    thread::available_parallelism().map_or(1, NonZeroUsize::get)
}

/// Every factor pair of `n`, searched digit by digit in `base`.
///
/// # Errors
///
/// The same as [`Lifter::new`]: `n < 2` or a base outside
/// `MIN_BASE..=MAX_BASE`.
pub fn factor_pairs(n: u128, base: u32) -> Result<LiftResult, LiftError> {
    Ok(Lifter::new(n, base)?.run())
}

/// The unsigned integer the search runs on.
///
/// Every value of a surviving node fits in the width of `N`: `A` and `B` are
/// below `base·√N`, and the carry is between 0 and `N`.
pub(crate) trait Word:
    Copy
    + Send
    + Sync
    + Ord
    + fmt::Debug
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Rem<Output = Self>
{
    const ZERO: Self;
    fn from_u32(value: u32) -> Self;
    /// Converts a value known to fit in this width.
    fn from_u128(value: u128) -> Self;
    fn checked_mul(self, other: Self) -> Option<Self>;
    fn isqrt(self) -> Self;
    /// The value of a remainder modulo the base.
    fn small(self) -> u32;
    fn to_u128(self) -> u128;
    /// Converts a value below 2⁵³, which `f64` holds exactly.
    fn to_f64(self) -> f64;
    /// Truncates a value that is not negative and fits in this width.
    fn from_f64(value: f64) -> Self;
}

macro_rules! impl_word {
    ($($t:ty),*) => {$(
        impl Word for $t {
            const ZERO: Self = 0;
            #[inline]
            fn from_u32(value: u32) -> Self {
                value.into()
            }
            #[inline]
            fn from_u128(value: u128) -> Self {
                Self::try_from(value).expect("the value fits in the width of N")
            }
            #[inline]
            fn checked_mul(self, other: Self) -> Option<Self> {
                <$t>::checked_mul(self, other)
            }
            #[inline]
            fn isqrt(self) -> Self {
                <$t>::isqrt(self)
            }
            #[inline]
            #[expect(clippy::cast_possible_truncation, reason = "only called on values below the base")]
            fn small(self) -> u32 {
                debug_assert!(self < Self::from(MAX_BASE));
                self as u32
            }
            #[inline]
            fn to_u128(self) -> u128 {
                self.into()
            }
            #[inline]
            // Each width fires only some of these lints, so `expect` does not fit.
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_possible_wrap,
                clippy::cast_precision_loss,
                reason = "only called on values below 2⁵³"
            )]
            fn to_f64(self) -> f64 {
                debug_assert!(self < 1 << f64::MANTISSA_DIGITS);
                // Through i64: x86-64 converts signed integers in one
                // instruction, unsigned ones in several.
                (self as i64) as f64
            }
            #[inline]
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "only called on quotients of values below 2⁵³"
            )]
            fn from_f64(value: f64) -> Self {
                (value as i64) as Self
            }
        }
    )*};
}

impl_word!(u64, u128);

/// A node of the search in the width `W`.
#[derive(Debug, Clone, Copy)]
struct Node<W> {
    a: W,
    b: W,
    modulus: W,
    /// `(N − A·B) / modulus`, never negative: pruning keeps `A·B ≤ N`.
    carry: W,
    level: u32,
    /// The units digit of `A`, fixed from level 1 on.
    a0: u32,
    /// The units digit of `B`, fixed from level 1 on.
    b0: u32,
    /// `A` changed at this level, so it has not been tested yet.
    fresh: bool,
}

impl Node<u128> {
    fn candidate(&self) -> Candidate {
        Candidate {
            a: self.a,
            b: self.b,
            level: self.level,
            modulus: self.modulus,
            carry: self.carry,
        }
    }
}

/// One search, with its constants in the width `W`.
struct Search<'t, W> {
    n: W,
    base: W,
    radix: u32,
    sqrt_n: W,
    /// `N` as an `f64` when it is below 2⁵³, so that `f64` holds it exactly
    /// and every carry too: then the search divides in `f64`, which is far
    /// faster than an integer division.
    exact_n: Option<f64>,
    /// The base as an `f64`.
    base_f64: f64,
    /// `b_floor_split[k] = (q·bᵏ, rem)` with `q·bᵏ + rem = max(⌈√N⌉, 2)`,
    /// the smallest value the larger factor can take.
    b_floor_split: Vec<(W, W)>,
    max_level: u32,
    table: &'t SolutionTable,
}

impl<W: Word> Search<'_, W> {
    fn node_of(&self, c: &Candidate) -> Node<W> {
        let base: u128 = u128::from(self.radix);
        let digit = |value: u128| u32::try_from(value % base).expect("a digit fits in u32");
        Node {
            a: W::from_u128(c.a),
            b: W::from_u128(c.b),
            modulus: W::from_u128(c.modulus),
            carry: W::from_u128(c.carry),
            level: c.level,
            a0: digit(c.a),
            b0: digit(c.b),
            fresh: false,
        }
    }

    fn root(&self) -> Node<W> {
        Node {
            a: W::ZERO,
            b: W::ZERO,
            modulus: W::from_u32(1),
            carry: self.n,
            level: 0,
            a0: 0,
            b0: 0,
            fresh: false,
        }
    }

    /// The smallest `B` with residue `r` modulo `bᵏ` (`k = level`, `r < bᵏ`):
    /// the first value of the residue class from `max(⌈√N⌉, 2) = q·bᵏ + rem`
    /// up. That is `q·bᵏ + r` when `r ≥ rem`, one `bᵏ` more otherwise; it
    /// needs no division, and this runs for every digit the search tries.
    #[inline]
    fn lower_b(&self, r: W, level: u32, modulus: W) -> W {
        let (whole, rem): (W, W) = self.b_floor_split[level as usize];
        if r >= rem {
            whole + r
        } else {
            whole + modulus + r
        }
    }

    /// `node` has no children: past the last digit, or `A` has no value left
    /// but its residue.
    #[inline]
    fn is_leaf(&self, a: W, modulus: W, level: u32) -> bool {
        level >= self.max_level || (a >= W::from_u32(2) && a + modulus > self.sqrt_n)
    }

    /// Appends the valid children of `node` to `out`. With `VISIT_LEAVES`,
    /// it visits the leaves at once instead: most of the tree is leaves, and
    /// they need neither a carry nor a place on the stack. Returns how many
    /// leaves it visited.
    fn expand<const VISIT_LEAVES: bool>(
        &self,
        node: &Node<W>,
        out: &mut Vec<Node<W>>,
        pairs: &mut Vec<(u128, u128)>,
        stats: &mut LiftStats,
    ) -> u64 {
        let two: W = W::from_u32(2);
        if self.is_leaf(node.a, node.modulus, node.level) {
            return 0;
        }
        let mut leaves: u64 = 0;
        let radix: u32 = self.radix;
        let m: W = node.modulus;
        let next_m: W = m * self.base;
        let carry_digit: u32 = self.low_digit(node.carry);
        // The units digit of B: unknown at the root, where it is chosen.
        let b_units: u32 = if node.level == 0 { 0 } else { node.b0 };
        // r = (carry − da·B0) mod base, kept up to date one da at a time.
        let mut next_r: u32 = carry_digit;

        for da in 0..radix {
            let r: u32 = next_r;
            next_r = if next_r >= b_units {
                next_r - b_units
            } else {
                next_r + radix - b_units
            };
            let step_a: W = W::from_u32(da);
            let a: W = node.a + step_a * m;
            let lower_a: W = if a >= two { a } else { a + next_m };
            if lower_a > self.sqrt_n {
                if a >= two {
                    // From here on lower_a == a, and larger digits only make it bigger.
                    break;
                }
                // a is 0 or 1: its bound is a + next_m, but the next digit may still fit.
                continue;
            }
            // (N − A'·B')/m = carry − da·B − db·A' must end in 0. Only the
            // units digits matter: B ends in b0 and A' ends in a0.
            let a0: u32 = if node.level == 0 { da } else { node.a0 };
            // Whether the children are leaves depends on A' alone.
            let leaf_a: bool = VISIT_LEAVES && self.is_leaf(a, next_m, node.level + 1);

            for &db in self.table.digits(a0, r) {
                let db: u32 = u32::from(db);
                if node.carry == W::ZERO && da == 0 && db == 0 {
                    // A·B = N already: a leading zero on both only repeats this node.
                    continue;
                }
                let lift_b: W = W::from_u32(db);
                let b: W = node.b + lift_b * m;
                match lower_a.checked_mul(self.lower_b(b, node.level + 1, next_m)) {
                    Some(bound) if bound <= self.n => {}
                    _ => continue,
                }
                if leaf_a {
                    if let Some((small, large)) = self.completed_by(a, da != 0) {
                        pairs.push((small.to_u128(), large.to_u128()));
                    }
                    // Counted all at once below: every leaf here has one level.
                    leaves += 1;
                    continue;
                }
                let b0: u32 = if node.level == 0 { db } else { node.b0 };
                // A'·B' ≤ N, so the new carry is not negative.
                let spent: W = step_a * node.b + lift_b * a;
                debug_assert!(spent <= node.carry);
                let shifted: W = node.carry - spent;
                debug_assert_eq!(shifted % self.base, W::ZERO);
                out.push(Node {
                    a,
                    b,
                    modulus: next_m,
                    carry: self.shift(shifted),
                    level: node.level + 1,
                    a0,
                    b0,
                    fresh: da != 0,
                });
            }
        }
        stats.record_many(node.level + 1, leaves);
        leaves
    }

    /// `carry mod base`.
    #[inline]
    fn low_digit(&self, carry: W) -> u32 {
        if self.exact_n.is_none() {
            return (carry % self.base).small();
        }
        // Rounding is monotonic and integers below 2⁵³ are exact, so the
        // rounded quotient is the true one or one more.
        let mut q: W = W::from_f64(carry.to_f64() / self.base_f64);
        if q * self.base > carry {
            q = q - W::from_u32(1);
        }
        (carry - q * self.base).small()
    }

    /// `value / base` for a multiple of the base.
    #[inline]
    fn shift(&self, value: W) -> W {
        if self.exact_n.is_none() {
            return value / self.base;
        }
        // The quotient is an integer below 2⁵³: the division gives it exactly.
        W::from_f64(value.to_f64() / self.base_f64)
    }

    /// The pair completed by `node`, tested only when its `A` is new.
    #[inline]
    fn completed(&self, node: &Node<W>) -> Option<(W, W)> {
        self.completed_by(node.a, node.fresh)
    }

    /// The pair `(a, N / a)` when `a` is new (`fresh`) and divides `N`.
    #[inline]
    fn completed_by(&self, a: W, fresh: bool) -> Option<(W, W)> {
        let two: W = W::from_u32(2);
        if !fresh || a < two || a > self.sqrt_n {
            return None;
        }
        if let Some(n) = self.exact_n {
            // An integer division is far slower than a float one. When a
            // divides N, N/a is an integer below 2⁵³, and a correctly
            // rounded division gives it exactly; when it does not, no
            // integer q has a·q = N. So the test is exact either way.
            let q: W = W::from_f64(n / a.to_f64());
            return (a * q == self.n).then_some((a, q));
        }
        (self.n % a == W::ZERO).then(|| (a, self.n / a))
    }

    /// Visits `node`: counts it and keeps the pair it completes, if any.
    #[inline]
    fn visit(&self, node: &Node<W>, pairs: &mut Vec<(u128, u128)>, stats: &mut LiftStats) {
        stats.record(node.level);
        if let Some((a, b)) = self.completed(node) {
            pairs.push((a.to_u128(), b.to_u128()));
        }
    }

    /// Walks the subtree of `start`, depth first, `start` included, and adds
    /// the nodes it visits to `progress` every `PROGRESS_STEP` nodes.
    fn walk(
        &self,
        start: Node<W>,
        pairs: &mut Vec<(u128, u128)>,
        stats: &mut LiftStats,
        progress: Option<&Progress>,
    ) {
        /// Few enough atomic adds that they cost nothing next to the walk.
        const PROGRESS_STEP: u64 = 1 << 16;
        let mut stack: Vec<Node<W>> = vec![start];
        let mut unreported: u64 = 0;
        while let Some(node) = stack.pop() {
            self.visit(&node, pairs, stats);
            let leaves: u64 = self.expand::<true>(&node, &mut stack, pairs, stats);
            if let Some(progress) = progress {
                unreported += u64::from(node.level > 0) + leaves;
                if unreported >= PROGRESS_STEP {
                    progress.add_nodes(unreported);
                    unreported = 0;
                }
            }
        }
        if let Some(progress) = progress {
            progress.add_nodes(unreported);
        }
    }

    fn run(&self, jobs: usize, progress: Option<&Progress>) -> (Vec<(u128, u128)>, LiftStats) {
        let mut pairs: Vec<(u128, u128)> = Vec::new();
        let mut stats: LiftStats = LiftStats::default();

        if jobs <= 1 && progress.is_none() {
            self.walk(self.root(), &mut pairs, &mut stats, None);
        } else {
            // With progress, one thread splits the tree too: the subtrees
            // count what is left.
            let jobs: usize = jobs.max(1);
            let frontier: Vec<Node<W>> = self.frontier(jobs, &mut pairs, &mut stats);
            if let Some(progress) = progress {
                progress.add_nodes(stats.total_nodes);
                progress.subtrees.store(frontier.len(), Ordering::Relaxed);
            }
            let next: AtomicUsize = AtomicUsize::new(0);
            let work = || {
                let mut own_pairs: Vec<(u128, u128)> = Vec::new();
                let mut own_stats: LiftStats = LiftStats::default();
                while let Some(node) = frontier.get(next.fetch_add(1, Ordering::Relaxed)) {
                    self.walk(*node, &mut own_pairs, &mut own_stats, progress);
                    if let Some(progress) = progress {
                        progress.subtrees_done.fetch_add(1, Ordering::Relaxed);
                    }
                }
                (own_pairs, own_stats)
            };
            if jobs == 1 {
                let (own_pairs, own_stats) = work();
                pairs.extend(own_pairs);
                stats.merge(&own_stats);
            } else {
                thread::scope(|scope| {
                    let workers: Vec<_> = (0..jobs.min(frontier.len()))
                        .map(|_| scope.spawn(work))
                        .collect();
                    for worker in workers {
                        let (own_pairs, own_stats) =
                            worker.join().expect("a search thread panicked");
                        pairs.extend(own_pairs);
                        stats.merge(&own_stats);
                    }
                });
            }
        }

        pairs.sort_unstable();
        pairs.dedup();
        (pairs, stats)
    }

    /// Expands the first levels, breadth first, until there are enough
    /// subtrees to keep `jobs` threads busy. The nodes expanded here are
    /// visited; the ones returned are not.
    fn frontier(
        &self,
        jobs: usize,
        pairs: &mut Vec<(u128, u128)>,
        stats: &mut LiftStats,
    ) -> Vec<Node<W>> {
        /// Subtrees differ a lot in size, so each thread gets many of them.
        const SUBTREES_PER_JOB: usize = 64;
        let wanted: usize = jobs.saturating_mul(SUBTREES_PER_JOB);
        let mut level: Vec<Node<W>> = vec![self.root()];
        let mut below: Vec<Node<W>> = Vec::new();
        while !level.is_empty() && level.len() < wanted {
            for node in &level {
                self.visit(node, pairs, stats);
                self.expand::<true>(node, &mut below, pairs, stats);
            }
            std::mem::swap(&mut level, &mut below);
            below.clear();
        }
        level
    }
}

/// For each `(a0, r)`, every digit `db` with `a0·db ≡ r (mod base)`, in one
/// flat array.
///
/// When `a0` is coprime with the base the list has exactly one digit.
#[derive(Debug, Clone)]
struct SolutionTable {
    radix: u32,
    /// `digits[starts[i]..starts[i + 1]]` holds the digits of `i = a0·base + r`.
    starts: Vec<u16>,
    digits: Vec<u8>,
}

impl SolutionTable {
    fn new(radix: u32) -> Self {
        let size: usize = usize::try_from(radix * radix).expect("base² fits in usize");
        let mut lists: Vec<Vec<u8>> = vec![Vec::new(); size];
        for a0 in 0..radix {
            for db in 0..radix {
                let index: usize = Self::index(radix, a0, (a0 * db) % radix);
                lists[index].push(u8::try_from(db).expect("a digit fits in u8"));
            }
        }
        let mut starts: Vec<u16> = Vec::with_capacity(size + 1);
        let mut digits: Vec<u8> = Vec::with_capacity(size);
        for list in &lists {
            starts.push(u16::try_from(digits.len()).expect("base² fits in u16"));
            digits.extend_from_slice(list);
        }
        starts.push(u16::try_from(digits.len()).expect("base² fits in u16"));
        Self {
            radix,
            starts,
            digits,
        }
    }

    #[inline]
    fn index(radix: u32, a0: u32, r: u32) -> usize {
        usize::try_from(a0 * radix + r).expect("an index below base² fits in usize")
    }

    #[inline]
    fn digits(&self, a0: u32, r: u32) -> &[u8] {
        let i: usize = Self::index(self.radix, a0, r);
        &self.digits[usize::from(self.starts[i])..usize::from(self.starts[i + 1])]
    }
}

/// `⌈√n⌉`.
fn ceil_sqrt(n: u128) -> u128 {
    let root: u128 = n.isqrt();
    if root * root == n { root } else { root + 1 }
}

/// How many digits `n` has in `base`.
#[must_use]
pub fn digit_count(mut n: u128, base: u32) -> u32 {
    let base: u128 = u128::from(base);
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

    fn pairs(n: u128) -> Vec<(u128, u128)> {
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
        let expected: Vec<(u128, u128)> = pairs(720);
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
        let n: u128 = 4_294_967_291 * 4_294_967_279;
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
            assert_eq!(c.carry, (100_160_063 - c.a * c.b) / 1_000);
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
        let table: SolutionTable = SolutionTable::new(10);
        for a0 in [1, 3, 7, 9] {
            for r in 0..10 {
                assert_eq!(table.digits(a0, r).len(), 1, "a0 = {a0}, r = {r}");
            }
        }
        assert_eq!(table.digits(3, 1), &[7], "3·7 = 21");
        // 5·db ends in 0 or 5 only: five digits each.
        assert_eq!(table.digits(5, 0), &[0, 2, 4, 6, 8]);
        assert!(table.digits(5, 1).is_empty(), "5·db never ends in 1");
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
        let search: Search<'_, u64> = lifter.search();
        // ⌈√100⌉ = 10: residue 3 mod 10 starts at 13, residue 0 at 10.
        assert_eq!(search.lower_b(3, 1, 10), 13);
        assert_eq!(search.lower_b(0, 1, 10), 10);
        assert_eq!(search.lower_b(42, 2, 100), 42);
        // ⌈√2⌉ = 2, and a factor is never 0 or 1.
        let small: Lifter = Lifter::new(2, 10).unwrap();
        let search: Search<'_, u64> = small.search();
        assert_eq!(search.lower_b(1, 1, 10), 11);
        assert_eq!(search.lower_b(2, 1, 10), 2);
    }

    #[test]
    fn float_divisions_match_the_integer_ones() {
        let largest: u128 = (1 << f64::MANTISSA_DIGITS) - 1;
        for (n, base) in [
            (largest, 10_u32),
            (largest, 36),
            (largest - 6, 7),
            (1_000_036_000_099, 10),
        ] {
            let lifter: Lifter = Lifter::new(n, base).unwrap();
            let search: Search<'_, u64> = lifter.search();
            assert!(search.exact_n.is_some());
            let n64: u64 = u64::try_from(n).unwrap();
            let base64: u64 = u64::from(base);
            let mut values: Vec<u64> = (0..2000).chain(n64 - 2000..=n64).collect();
            values.extend((0..64).map(|k| n64 >> k));
            for x in values {
                assert_eq!(
                    u64::from(search.low_digit(x)),
                    x % base64,
                    "x={x} base={base}"
                );
                let multiple: u64 = x - x % base64;
                assert_eq!(
                    search.shift(multiple),
                    multiple / base64,
                    "x={multiple} base={base}"
                );
            }
            let root: u64 = search.sqrt_n;
            for a in (2..2000).chain(root - 2000..=root) {
                let expected: Option<(u64, u64)> = n64.is_multiple_of(a).then(|| (a, n64 / a));
                assert_eq!(search.completed_by(a, true), expected, "n={n} a={a}");
            }
        }
        // Above 2⁵³ the search divides integers.
        let lifter: Lifter = Lifter::new(1 << f64::MANTISSA_DIGITS, 10).unwrap();
        assert!(lifter.search::<u64>().exact_n.is_none());
    }

    #[test]
    fn lower_bound_of_b_matches_the_division() {
        for (n, base) in [
            (100_u128, 10_u32),
            (2, 10),
            (1_000_036_000_099, 10),
            (97 * 89, 7),
            (1 << 40, 2),
        ] {
            let lifter: Lifter = Lifter::new(n, base).unwrap();
            let search: Search<'_, u64> = lifter.search();
            let floor: u64 = u64::try_from(lifter.ceil_sqrt_n.max(2)).unwrap();
            let mut modulus: u64 = 1;
            for level in 0..=lifter.max_level {
                for r in (0..modulus).step_by(usize::try_from(modulus / 50 + 1).unwrap()) {
                    let expected: u64 = if r >= floor {
                        r
                    } else {
                        r + (floor - r).div_ceil(modulus) * modulus
                    };
                    assert_eq!(
                        search.lower_b(r, level, modulus),
                        expected,
                        "n={n} base={base} level={level} r={r}"
                    );
                }
                modulus *= u64::from(base);
            }
        }
    }

    #[test]
    fn ceil_sqrt_works() {
        assert_eq!(ceil_sqrt(2), 2);
        assert_eq!(ceil_sqrt(4), 2);
        assert_eq!(ceil_sqrt(5), 3);
        // 10007² < N < 10008² = N + 1.
        assert_eq!(ceil_sqrt(100_160_063), 10_008);
        assert_eq!(ceil_sqrt(u128::from(u64::MAX)), 1 << 32);
        assert_eq!(ceil_sqrt(u128::MAX), 1 << 64);
    }

    #[test]
    fn digit_count_works() {
        assert_eq!(digit_count(0, 10), 1);
        assert_eq!(digit_count(9, 10), 1);
        assert_eq!(digit_count(10, 10), 2);
        assert_eq!(digit_count(255, 2), 8);
        assert_eq!(digit_count(u128::from(u64::MAX), 10), 20);
        assert_eq!(digit_count(u128::MAX, 10), 39);
    }

    #[test]
    fn carry_arithmetic_stays_exact_for_the_largest_number() {
        // The largest N in base 36 has the largest values the u128 core sees:
        // check the first levels against A·B + carry·modulus = N.
        for n in [u128::from(u64::MAX), u128::MAX] {
            let lifter: Lifter = Lifter::new(n, 36).unwrap();
            let mut level: Vec<Candidate> = vec![lifter.root()];
            for _ in 0..3 {
                level = level.iter().flat_map(|c| lifter.children(c)).collect();
                assert!(!level.is_empty(), "a level of the search is empty");
                for c in &level {
                    assert_eq!(c.a * c.b + c.carry * c.modulus, n);
                }
            }
            assert_eq!(lifter.number(), n);
            assert_eq!(lifter.base(), 36);
        }
    }

    #[test]
    fn keeps_the_true_factor_above_u64() {
        // 1000003·(2^64 − 59), with 2^64 − 59 the largest prime below 2^64.
        // A full search needs about √N nodes, too many for a unit test, so
        // follow the branch of the true A and check that it survives every
        // level and completes the pair.
        let p: u128 = 1_000_003;
        let q: u128 = u128::from(u64::MAX) - 58;
        for base in [2, 10, 36] {
            let lifter: Lifter = Lifter::new(p * q, base).unwrap();
            let mut node: Candidate = lifter.root();
            while node.modulus <= p {
                node = lifter
                    .children(&node)
                    .into_iter()
                    .find(|c| c.a == p % c.modulus && c.b == q % c.modulus)
                    .expect("the branch of the true factor was pruned");
            }
            assert_eq!(lifter.completed_pair(&node), Some((p, q)), "base {base}");
        }
    }

    #[test]
    fn both_widths_agree_on_the_same_number() {
        let lifter: Lifter = Lifter::new(100_160_063, 7).unwrap();
        let (narrow, narrow_stats) = lifter.search::<u64>().run(1, None);
        let (wide, wide_stats) = lifter.search::<u128>().run(1, None);
        assert_eq!(narrow, wide);
        assert_eq!(narrow_stats, wide_stats);
    }

    #[test]
    fn parallel_search_matches_the_sequential_one() {
        let numbers: [u128; 6] = [2, 12, 97, 720_720, 100_160_063, 1_000_036_000_099];
        for n in numbers {
            for base in [2, 3, 10, 16, 36] {
                let lifter: Lifter = Lifter::new(n, base).unwrap();
                let sequential: LiftResult = lifter.run();
                for jobs in [0, 2, 3, 8] {
                    assert_eq!(
                        lifter.run_parallel(jobs),
                        sequential,
                        "n = {n}, base {base}, {jobs} jobs"
                    );
                }
            }
        }
    }

    #[test]
    fn parallel_search_matches_in_the_wide_width() {
        let lifter: Lifter = Lifter::new(100_160_063, 7).unwrap();
        assert_eq!(
            lifter.search::<u128>().run(4, None),
            lifter.search::<u128>().run(1, None)
        );
    }

    #[test]
    fn progress_ends_at_the_totals_and_does_not_change_the_result() {
        for (number, base) in [
            (100_160_063, 10),
            (720, 10),
            (97, 2),
            (1_000_036_000_099, 30),
        ] {
            let lifter: Lifter = Lifter::new(number, base).unwrap();
            let plain: LiftResult = lifter.run();
            for jobs in [1, 4] {
                let progress: Progress = Progress::default();
                let result: LiftResult = lifter.run_with_progress(jobs, &progress);
                assert_eq!(result, plain, "N = {number}, base {base}, {jobs} jobs");
                assert_eq!(progress.nodes(), plain.stats.total_nodes);
                assert_eq!(progress.subtrees_done(), progress.subtrees());
            }
        }
    }

    #[test]
    fn merging_stats_adds_every_level() {
        let mut total: LiftStats = LiftStats {
            per_level: vec![1, 2],
            total_nodes: 3,
        };
        total.merge(&LiftStats {
            per_level: vec![10, 20, 30],
            total_nodes: 60,
        });
        assert_eq!(total.per_level, vec![11, 22, 30]);
        assert_eq!(total.total_nodes, 63);
    }
}
