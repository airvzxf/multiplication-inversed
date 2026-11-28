// SPDX-License-Identifier: AGPL-3.0-or-later
//! Reference algorithms to check and measure the digit-lifting search.
//!
//! * Trial division: the oracle for the tests, and the method the lifting
//!   search turns out to be equivalent to.
//! * Pollard's rho (Brent's variant): a classic fast method, to show the gap.

use crate::lifting::Word;

/// Every pair `(A, B)` with `2 ≤ A ≤ B` and `A·B = n`, sorted by `A`.
#[must_use]
pub fn all_factor_pairs(n: u128) -> Vec<(u128, u128)> {
    (2..=n.isqrt())
        .filter(|d| n.is_multiple_of(*d))
        .map(|d| (d, n / d))
        .collect()
}

/// The smallest prime factor of `n` by trial division, and how many
/// divisions it took. Returns `None` when `n` is prime (or below 2).
///
/// Only 2, 3, 5 and numbers ending in 1, 3, 7 or 9 are tried, the same digits
/// the lifting search keeps for the units. The divisions run on `u64` when
/// `n` fits in it.
#[must_use]
pub fn trial_division(n: u128) -> (Option<u128>, u64) {
    match u64::try_from(n) {
        Ok(narrow) => trial_division_in(narrow),
        Err(_) => trial_division_in(n),
    }
}

fn trial_division_in<W: Word>(n: W) -> (Option<u128>, u64) {
    let zero: W = W::ZERO;
    let mut divisions: u64 = 0;
    if n < W::from_u32(4) {
        return (None, divisions);
    }
    for p in [2, 3, 5] {
        let p: W = W::from_u32(p);
        divisions += 1;
        if n % p == zero {
            return (if n == p { None } else { Some(p.to_u128()) }, divisions);
        }
    }
    let limit: W = n.isqrt();
    let ten: W = W::from_u32(10);
    let mut base: W = zero;
    loop {
        for offset in [1, 3, 7, 9] {
            let d: W = base + W::from_u32(offset);
            if d < W::from_u32(7) {
                continue;
            }
            if d > limit {
                return (None, divisions);
            }
            divisions += 1;
            if n % d == zero {
                return (Some(d.to_u128()), divisions);
            }
        }
        base = base + ten;
    }
}

fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    let product: u128 = u128::from(a) * u128::from(b);
    u64::try_from(product % u128::from(m)).expect("a remainder below m fits in u64")
}

/// `(a + b) mod m` without overflow: the sum can pass `u64::MAX` when `m` is
/// above `2^63`.
fn add_mod(a: u64, b: u64, m: u64) -> u64 {
    let sum: u128 = u128::from(a) + u128::from(b);
    u64::try_from(sum % u128::from(m)).expect("a remainder below m fits in u64")
}

fn pow_mod(mut base: u64, mut exp: u64, m: u64) -> u64 {
    let mut result: u64 = 1 % m;
    base %= m;
    while exp > 0 {
        if exp & 1 == 1 {
            result = mul_mod(result, base, m);
        }
        base = mul_mod(base, base, m);
        exp >>= 1;
    }
    result
}

/// Deterministic Miller–Rabin for every `u64`.
#[must_use]
pub fn is_prime(n: u64) -> bool {
    const WITNESSES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    if n < 2 {
        return false;
    }
    for p in WITNESSES {
        if n.is_multiple_of(p) {
            return n == p;
        }
    }
    let mut d: u64 = n - 1;
    let mut s: u32 = 0;
    while d.is_multiple_of(2) {
        d /= 2;
        s += 1;
    }
    'witness: for a in WITNESSES {
        let mut x: u64 = pow_mod(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = mul_mod(x, x, n);
            if x == n - 1 {
                continue 'witness;
            }
        }
        return false;
    }
    true
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// A non-trivial factor of `n` with Pollard's rho (Brent's variant).
/// Returns `None` when `n` is prime or below 4.
#[must_use]
#[allow(
    clippy::many_single_char_names,
    reason = "the names follow the usual notation of Brent's algorithm"
)]
pub fn pollard_rho(n: u64) -> Option<u64> {
    const BATCH: u64 = 128;
    if n < 4 || is_prime(n) {
        return None;
    }
    if n.is_multiple_of(2) {
        return Some(2);
    }
    for c in 1..n {
        let f = |x: u64| add_mod(mul_mod(x, x, n), c, n);
        let mut y: u64 = 2;
        let mut r: u64 = 1;
        let mut q: u64 = 1;
        let mut g: u64 = 1;
        let mut x: u64 = y;
        let mut ys: u64 = y;
        while g == 1 {
            x = y;
            for _ in 0..r {
                y = f(y);
            }
            let mut k: u64 = 0;
            while k < r && g == 1 {
                ys = y;
                for _ in 0..BATCH.min(r - k) {
                    y = f(y);
                    q = mul_mod(q, x.abs_diff(y), n);
                }
                g = gcd(q, n);
                k += BATCH;
            }
            r *= 2;
        }
        if g == n {
            // The batch overshot: walk again one step at a time.
            loop {
                ys = f(ys);
                g = gcd(x.abs_diff(ys), n);
                if g > 1 {
                    break;
                }
            }
        }
        if g != n {
            return Some(g);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_factor_pairs_works() {
        assert_eq!(all_factor_pairs(12), vec![(2, 6), (3, 4)]);
        assert!(all_factor_pairs(13).is_empty(), "13 is prime");
        assert_eq!(all_factor_pairs(4), vec![(2, 2)]);
    }

    #[test]
    fn trial_division_works() {
        assert_eq!(trial_division(221).0, Some(13));
        assert_eq!(trial_division(49).0, Some(7));
        assert_eq!(trial_division(25).0, Some(5));
        assert_eq!(trial_division(97).0, None);
        assert_eq!(trial_division(2).0, None);
        assert_eq!(trial_division(100_160_063).0, Some(10_007));
        // Above u64 the divisions run on u128.
        assert_eq!(trial_division(7 * (1_u128 << 64)).0, Some(2));
        assert_eq!(trial_division(7 * ((1_u128 << 64) + 1)).0, Some(7));
    }

    #[test]
    fn is_prime_works() {
        let primes: Vec<u64> = (0..100).filter(|&n| is_prime(n)).collect();
        assert_eq!(primes.len(), 25);
        assert!(is_prime(18_446_744_073_709_551_557)); // largest u64 prime
        assert!(!is_prime(3_215_031_751)); // strong pseudoprime to bases 2, 3, 5, 7
    }

    #[test]
    fn add_mod_does_not_overflow() {
        let m: u64 = u64::MAX - 58; // above 2^63
        assert_eq!(add_mod(m - 1, 2, m), 1);
        assert_eq!(add_mod(m - 1, m - 1, m), m - 2);
        assert_eq!(add_mod(3, 4, 10), 7);
    }

    #[test]
    fn pollard_rho_works() {
        for n in [221_u64, 8633, 100_160_063, 4_294_967_291 * 4_294_967_279] {
            let f: u64 = pollard_rho(n).unwrap();
            assert!(f > 1 && f < n && n % f == 0, "{n}");
        }
        assert_eq!(pollard_rho(97), None);
    }
}
