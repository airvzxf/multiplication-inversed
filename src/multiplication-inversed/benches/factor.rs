// SPDX-License-Identifier: AGPL-3.0-or-later
//! Lifting search vs trial division vs Pollard's rho on semiprimes p·q with
//! p and q of similar size (the hardest case for the first two).

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use multiplication_inversed::baseline::{pollard_rho, trial_division};
use multiplication_inversed::lifting::factor_pairs;
use std::hint::black_box;

const SEMIPRIMES: [(&str, u128); 4] = [
    ("6 digits", 1_009 * 1_013),
    ("8 digits", 10_007 * 10_009),
    ("10 digits", 100_003 * 100_019),
    ("12 digits", 1_000_003 * 1_000_033),
];

fn bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("semiprime");
    for (name, n) in SEMIPRIMES {
        group.bench_with_input(BenchmarkId::new("lifting", name), &n, |b, &n| {
            b.iter(|| factor_pairs(black_box(n), 10));
        });
        group.bench_with_input(BenchmarkId::new("trial_division", name), &n, |b, &n| {
            b.iter(|| trial_division(black_box(n)));
        });
        group.bench_with_input(BenchmarkId::new("pollard_rho", name), &n, |b, &n| {
            b.iter(|| pollard_rho(black_box(u64::try_from(n).unwrap())));
        });
    }
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
