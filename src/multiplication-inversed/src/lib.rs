// SPDX-License-Identifier: AGPL-3.0-or-later
//! Inverse multiplication: find the factors of `N` digit by digit, starting
//! from the units.
//!
//! * [`lifting`]: the search itself, correct for any base from 2 to 36.
//! * [`baseline`]: trial division and Pollard's rho, to check and compare.
//! * [`search_tree`] and [`export`]: the search as a tree, for DOT and CSV.

pub mod baseline;
pub mod export;
pub mod lifting;
pub mod search_tree;
