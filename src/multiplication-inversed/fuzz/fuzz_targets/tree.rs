// SPDX-License-Identifier: AGPL-3.0-or-later
//! Building, filtering and exporting a search tree never panics, and the tree
//! finds only true pairs (all of them when it is not cut).
#![no_main]

use libfuzzer_sys::fuzz_target;
use multiplication_inversed::baseline::all_factor_pairs;
use multiplication_inversed::export::{write_csv, write_dot};
use multiplication_inversed::lifting::{Lifter, MAX_BASE, MIN_BASE};
use multiplication_inversed::search_tree::SearchTree;

fuzz_target!(|input: (u32, u8, u16)| {
    let (raw, raw_base, raw_nodes) = input;
    let n = u128::from(raw % 1_000_000);
    let base = MIN_BASE + u32::from(raw_base) % (MAX_BASE - MIN_BASE + 1);
    let max_nodes = usize::from(raw_nodes % 4_096) + 1;
    let Ok(lifter) = Lifter::new(n, base) else {
        return;
    };
    let tree = SearchTree::build(&lifter, max_nodes);
    let all = all_factor_pairs(n);
    let pairs = tree.pairs();
    assert!(
        pairs.iter().all(|pair| all.contains(pair)),
        "N = {n}, base {base}"
    );
    if !tree.truncated {
        assert_eq!(pairs, all, "N = {n}, base {base}");
    }
    for view in [&tree, &tree.success_only()] {
        let mut dot = Vec::new();
        write_dot(view, &mut dot).unwrap();
        let mut csv = Vec::new();
        write_csv(view, &mut csv).unwrap();
    }
});
