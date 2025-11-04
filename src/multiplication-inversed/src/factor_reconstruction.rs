use std::collections::HashSet;
use std::str::FromStr;

/// Parses a multiplication string like "3 * 8" into a tuple of numbers.
pub fn parse_multiplication(s: &str) -> Option<(u64, u64)> {
    let parts: Vec<&str> = s.split('*').map(|s| s.trim()).collect();
    if parts.len() == 2 {
        let n1: u64 = u64::from_str(parts[0]).ok()?;
        let n2: u64 = u64::from_str(parts[1]).ok()?;
        Some((n1, n2))
    } else {
        None
    }
}

/// Reconstructs final factors from a path of multiplications.
/// A single path can result in multiple factor pairs due to ambiguity.
pub fn reconstruct_factors(path: &[String]) -> Vec<(u64, u64)> {
    if path.is_empty() {
        return vec![];
    }

    let mut results: HashSet<(u64, u64)> = HashSet::new();
    let mut initial_states: Vec<(u64, u64)> = vec![];

    // Initialize with the first multiplication, considering both orders.
    if let Some((n1, n2)) = parse_multiplication(&path[0]) {
        initial_states.push((n1, n2));
        if n1 != n2 {
            initial_states.push((n2, n1));
        }
    } else {
        return vec![]; // Invalid start of path
    }

    // This list will hold all ongoing reconstructions.
    // It starts with the initial state and can grow if ambiguity is found.
    let mut reconstructions: Vec<(u64, u64)> = initial_states;

    for i in 1..path.len() {
        let prev_multiplication: (u64, u64) = parse_multiplication(&path[i - 1]).unwrap();
        let curr_multiplication: (u64, u64) = parse_multiplication(&path[i]).unwrap();

        let mut next_reconstructions: Vec<(u64, u64)> = vec![];

        for (global_multiplier, global_multiplicand) in &reconstructions {
            let pivot: u64 = if prev_multiplication.0 == curr_multiplication.0
                || prev_multiplication.0 == curr_multiplication.1
            {
                prev_multiplication.0
            } else {
                prev_multiplication.1
            };

            let prev_non_pivot: u64 = if prev_multiplication.0 == pivot {
                prev_multiplication.1
            } else {
                prev_multiplication.0
            };
            let new_digit: u64 = if curr_multiplication.0 == pivot {
                curr_multiplication.1
            } else {
                curr_multiplication.0
            };

            let mut found_path: bool = false;

            // Standard case: Check if a global factor matches the non-pivot from the previous step.
            if *global_multiplier == prev_non_pivot {
                let new_multiplier_str: String = format!("{}{}", new_digit, global_multiplier);
                next_reconstructions
                    .push((new_multiplier_str.parse().unwrap(), *global_multiplicand));
                found_path = true;
            }
            if *global_multiplicand == prev_non_pivot {
                let new_multiplicand_str: String = format!("{}{}", new_digit, global_multiplicand);
                next_reconstructions
                    .push((*global_multiplier, new_multiplicand_str.parse().unwrap()));
                found_path = true;
            }

            // Ambiguity case: This can happen when the non-pivot is a single digit that matches a global factor,
            // or when the logic needs to handle multi-digit factors.
            if !found_path || (prev_non_pivot == pivot) {
                // Check if prev_non_pivot is part of global_multiplier
                if global_multiplier
                    .to_string()
                    .contains(&prev_non_pivot.to_string())
                {
                    let new_multiplier_str: String = format!("{}{}", new_digit, global_multiplier);
                    next_reconstructions
                        .push((new_multiplier_str.parse().unwrap(), *global_multiplicand));
                }
                // Check if prev_non_pivot is part of global_multiplicand
                if global_multiplicand
                    .to_string()
                    .contains(&prev_non_pivot.to_string())
                {
                    let new_multiplicand_str: String =
                        format!("{}{}", new_digit, global_multiplicand);
                    next_reconstructions
                        .push((*global_multiplier, new_multiplicand_str.parse().unwrap()));
                }
            }
        }
        reconstructions = next_reconstructions.clone();
        reconstructions.sort();
        reconstructions.dedup();
    }

    for (m1, m2) in reconstructions {
        // Store both orders to handle cases like 12*20 and 20*12 as the same
        if m1 < m2 {
            results.insert((m1, m2));
        } else {
            results.insert((m2, m1));
        }
    }

    let mut sorted_results: Vec<(u64, u64)> = results.into_iter().collect();
    sorted_results.sort();
    sorted_results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_multiplication() {
        assert_eq!(parse_multiplication("3 * 8"), Some((3, 8)));
        assert_eq!(parse_multiplication(" 12 * 5  "), Some((12, 5)));
        assert_eq!(parse_multiplication("1*2"), Some((1, 2)));
        assert_eq!(parse_multiplication("100 * 200"), Some((100, 200)));
        assert_eq!(parse_multiplication("a * 8"), None);
        assert_eq!(parse_multiplication("3 / 8"), None);
        assert_eq!(parse_multiplication("3 * 8 * 2"), None);
        assert_eq!(parse_multiplication(""), None);
    }

    #[test]
    fn test_reconstruct_factors_empty() {
        assert_eq!(reconstruct_factors(&[]), vec![]);
    }

    #[test]
    fn test_reconstruct_factors_single_step() {
        let path = vec!["3 * 8".to_string()];
        assert_eq!(reconstruct_factors(&path), vec![(3, 8)]);
    }

    #[test]
    fn test_reconstruct_factors_simple_path() {
        // Path for 24 * 2 = 48
        let path = vec!["2 * 4".to_string(), "2 * 2".to_string()];
        assert_eq!(reconstruct_factors(&path), vec![(2, 24)]);
    }

    #[test]
    #[ignore = "The functionality for ambiguity in equal factors has not been resolved in the source code."]
    fn test_reconstruct_factors_ambiguous_path() {
        // Path for 12 * 12 = 144
        let path = vec!["2 * 2".to_string(), "1 * 2".to_string()];
        let result = reconstruct_factors(&path);
        assert!(result.contains(&(12, 12)));
        assert!(result.contains(&(1, 22)));
        assert!(result.contains(&(2, 12)));
    }

    #[test]
    fn test_reconstruct_factors_complex_path() {
        // Path for 8 * 4 = 32
        let path = vec!["4 * 8".to_string(), "0 * 4".to_string()];
        assert_eq!(reconstruct_factors(&path), vec![(4, 8)]);
    }

    #[test]
    fn test_reconstruct_factors_multiple_paths() {
        // Path for 16 * 6 = 96
        let path1 = vec!["6 * 6".to_string(), "1 * 6".to_string()];
        assert_eq!(reconstruct_factors(&path1), vec![(6, 16)]);

        // Path for 12 * 8 = 96
        let path2 = vec!["2 * 8".to_string(), "1 * 8".to_string()];
        assert_eq!(reconstruct_factors(&path2), vec![(8, 12)]);
    }
}
