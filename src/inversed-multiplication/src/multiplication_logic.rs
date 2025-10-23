//! This module contains the logic for finding inverse multiplication pairs.

/// Given a number, this function finds pairs of single-digit numbers (a, b)
/// such that the last digit of a * b is equal to the last digit of the input number.
///
/// The function only returns unique pairs where a <= b.
///
/// # Arguments
///
/// * `number` - A positive integer.
///
/// # Returns
///
/// A vector of tuples, where each tuple contains a pair of factors.
pub fn find_inverse_multiplication_pairs(number: u64) -> Vec<(u8, u8)> {
    let last_digit = (number % 10) as u8;

    match last_digit {
        0 => vec![(0, 0), (0, 1), (0, 2), (0, 3), (0, 4), (0, 5), (0, 6), (0, 7), (0, 8), (0, 9), (2, 5), (4, 5), (5, 6), (5, 8)],
        1 => vec![(1, 1), (3, 7), (9, 9)],
        2 => vec![(1, 2), (2, 6), (3, 4), (4, 8), (6, 7), (8, 9)],
        3 => vec![(1, 3), (7, 9)],
        4 => vec![(1, 4), (2, 2), (2, 7), (3, 8), (4, 6), (6, 9), (8, 8)],
        5 => vec![(1, 5), (3, 5), (5, 5), (5, 7), (5, 9)],
        6 => vec![(1, 6), (2, 3), (2, 8), (4, 4), (4, 9), (6, 6), (7, 8)],
        7 => vec![(1, 7), (3, 9)],
        8 => vec![(1, 8), (2, 4), (2, 9), (3, 6), (4, 7), (6, 8)],
        9 => vec![(1, 9), (3, 3), (7, 7)],
        _ => vec![], // Should not happen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_inverse_multiplication_pairs() {
        // Test case for 3
        let pairs_for_3 = find_inverse_multiplication_pairs(3);
        assert_eq!(pairs_for_3, vec![(1, 3), (7, 9)]);

        let pairs_for_13 = find_inverse_multiplication_pairs(13);
        assert_eq!(pairs_for_13, vec![(1, 3), (7, 9)]);

        // Test case for 8
        let pairs_for_8 = find_inverse_multiplication_pairs(8);
        assert_eq!(pairs_for_8, vec![(1, 8), (2, 4), (2, 9), (3, 6), (4, 7), (6, 8)]);

        // Test case for 0
        let pairs_for_0 = find_inverse_multiplication_pairs(10);
        assert_eq!(pairs_for_0, vec![(0, 0), (0, 1), (0, 2), (0, 3), (0, 4), (0, 5), (0, 6), (0, 7), (0, 8), (0, 9), (2, 5), (4, 5), (5, 6), (5, 8)]);

        // Test case for 1
        let pairs_for_1 = find_inverse_multiplication_pairs(81);
        assert_eq!(pairs_for_1, vec![(1, 1), (3, 7), (9, 9)]);
    }
}