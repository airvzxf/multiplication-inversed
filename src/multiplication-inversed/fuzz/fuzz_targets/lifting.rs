// SPDX-License-Identifier: AGPL-3.0-or-later
//! The lifting search, serial and parallel, returns exactly the pairs of
//! trial division for any `N` below 10^8 and any base.
#![no_main]

use libfuzzer_sys::fuzz_target;
use multiplication_inversed::baseline::all_factor_pairs;
use multiplication_inversed::lifting::{Lifter, MAX_BASE, MIN_BASE};

fuzz_target!(|input: (u64, u8, u8)| {
    let (raw, raw_base, raw_jobs) = input;
    // Small enough that both searches stay fast: the cost grows as √N.
    let n = u128::from(raw % 100_000_000);
    let base = MIN_BASE + u32::from(raw_base) % (MAX_BASE - MIN_BASE + 1);
    let jobs = usize::from(raw_jobs % 4) + 1;
    let Ok(lifter) = Lifter::new(n, base) else {
        assert!(n < 2, "Lifter::new rejected N = {n}, base {base}");
        return;
    };
    let result = lifter.run_parallel(jobs);
    assert_eq!(result.pairs, all_factor_pairs(n), "N = {n}, base {base}");
    assert_eq!(result, lifter.run(), "N = {n}, base {base}, {jobs} jobs");
});
