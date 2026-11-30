// SPDX-License-Identifier: AGPL-3.0-or-later
//! The lifting search must return exactly the pairs trial division finds.

use multiplication_inversed::baseline::{all_factor_pairs, is_prime, pollard_rho, trial_division};
use multiplication_inversed::lifting::{Lifter, MAX_BASE, MIN_BASE, factor_pairs};
use multiplication_inversed::search_tree::SearchTree;
use proptest::prelude::*;

#[test]
fn exhaustive_base_10_up_to_20_000() {
    for n in 2..20_000_u128 {
        assert_eq!(
            factor_pairs(n, 10).unwrap().pairs,
            all_factor_pairs(n),
            "N = {n}"
        );
    }
}

#[test]
fn exhaustive_every_base_up_to_1_000() {
    for base in MIN_BASE..=MAX_BASE {
        for n in 2..1_000_u128 {
            assert_eq!(
                factor_pairs(n, base).unwrap().pairs,
                all_factor_pairs(n),
                "N = {n}, base {base}"
            );
        }
    }
}

#[test]
fn semiprimes_of_known_primes() {
    let primes: [u128; 6] = [101, 1_009, 10_007, 65_521, 104_729, 1_000_003];
    for &p in &primes {
        for &q in &primes {
            if p <= q {
                let n: u128 = p * q;
                assert_eq!(
                    factor_pairs(n, 10).unwrap().pairs,
                    all_factor_pairs(n),
                    "N = {n}"
                );
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    #[test]
    fn matches_trial_division_below_a_million(n in 2..1_000_000_u128, base in MIN_BASE..=MAX_BASE) {
        prop_assert_eq!(factor_pairs(n, base).unwrap().pairs, all_factor_pairs(n));
    }

    #[test]
    fn every_pair_is_a_real_factorization(n in 2..100_000_000_u128) {
        let result = factor_pairs(n, 10).unwrap();
        for &(a, b) in &result.pairs {
            prop_assert!(2 <= a && a <= b && a * b == n);
        }
        prop_assert_eq!(result.pairs.is_empty(), is_prime(u64::try_from(n).unwrap()));
    }

    #[test]
    fn parallel_search_matches_the_serial_one(
        n in 2..10_000_000_u128,
        base in MIN_BASE..=MAX_BASE,
        jobs in 2..6_usize,
    ) {
        let lifter = Lifter::new(n, base).unwrap();
        prop_assert_eq!(lifter.run_parallel(jobs), lifter.run());
    }

    #[test]
    fn a_whole_tree_finds_the_same_pairs(n in 2..20_000_u128, base in MIN_BASE..=MAX_BASE) {
        let lifter = Lifter::new(n, base).unwrap();
        let tree = SearchTree::build(&lifter, 1_000_000);
        prop_assert!(!tree.truncated);
        prop_assert_eq!(tree.pairs(), all_factor_pairs(n));
    }

    #[test]
    fn a_cut_tree_finds_only_true_pairs(
        n in 2..1_000_000_u128,
        base in MIN_BASE..=MAX_BASE,
        max_nodes in 1..500_usize,
    ) {
        let lifter = Lifter::new(n, base).unwrap();
        let tree = SearchTree::build(&lifter, max_nodes);
        prop_assert!(tree.graph.node_count() <= max_nodes);
        let all = all_factor_pairs(n);
        for pair in tree.pairs() {
            prop_assert!(all.contains(&pair), "{:?} is not a pair of {}", pair, n);
        }
    }

    #[test]
    fn primality_agrees_with_trial_division(n in 0..10_000_000_000_u64) {
        let prime = n >= 2 && trial_division(u128::from(n)).0.is_none();
        prop_assert_eq!(is_prime(n), prime);
    }

    #[test]
    fn pollard_rho_finds_a_proper_divisor(n in 0..u64::MAX) {
        match pollard_rho(n) {
            Some(d) => prop_assert!(1 < d && d < n && n % d == 0, "{} is not a divisor of {}", d, n),
            None => prop_assert!(n < 4 || is_prime(n)),
        }
    }
}
