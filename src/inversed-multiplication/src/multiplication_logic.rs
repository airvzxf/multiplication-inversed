//! This module contains the logic for finding inverse multiplication pairs.

/// Given a number, this function finds pairs of single-digit numbers (a, b)
/// such that the last digit of a * b is equal to the last digit of the input number.
///
/// # Arguments
///
/// * `number` - A positive integer.
///
/// # Returns
///
/// A vector of tuples, where each tuple contains a pair of factors and the resulting product's tens and units digits.
pub fn find_inverse_multiplication_pairs(number: u64) -> Vec<(u8, u8, u8, u8)> {
    let last_digit = (number % 10) as u8;
    let mut pairs = Vec::new();

    for a in 0..=9 {
        for b in a..=9 {
            let product = a * b;
            if product % 10 == last_digit {
                pairs.push((a, b, (product / 10) as u8, (product % 10) as u8));
                if a != b {
                    pairs.push((b, a, (product / 10) as u8, (product % 10) as u8));
                }
            }
        }
    }
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_inverse_multiplication_pairs() {
        // Test case for 3
        let mut pairs_for_3 = find_inverse_multiplication_pairs(3);
        pairs_for_3.sort();
        let mut expected_pairs_for_3 = vec![(1, 3, 0, 3), (3, 1, 0, 3), (7, 9, 6, 3), (9, 7, 6, 3)];
        expected_pairs_for_3.sort();
        assert_eq!(pairs_for_3, expected_pairs_for_3);

        let mut pairs_for_13 = find_inverse_multiplication_pairs(13);
        pairs_for_13.sort();
        assert_eq!(pairs_for_13, expected_pairs_for_3);

        // Test case for 8
        let mut pairs_for_8 = find_inverse_multiplication_pairs(8);
        pairs_for_8.sort();
        let mut expected_pairs_for_8 = vec![(1, 8, 0, 8), (8, 1, 0, 8), (2, 4, 0, 8), (4, 2, 0, 8), (2, 9, 1, 8), (9, 2, 1, 8), (3, 6, 1, 8), (6, 3, 1, 8), (4, 7, 2, 8), (7, 4, 2, 8), (6, 8, 4, 8), (8, 6, 4, 8)];
        expected_pairs_for_8.sort();
        assert_eq!(pairs_for_8, expected_pairs_for_8);

        // Test case for 0
        let mut pairs_for_0 = find_inverse_multiplication_pairs(10);
        pairs_for_0.sort();
        let mut expected_pairs_for_0 = vec![(0, 0, 0, 0), (0, 1, 0, 0), (1, 0, 0, 0), (0, 2, 0, 0), (2, 0, 0, 0), (0, 3, 0, 0), (3, 0, 0, 0), (0, 4, 0, 0), (4, 0, 0, 0), (0, 5, 0, 0), (5, 0, 0, 0), (0, 6, 0, 0), (6, 0, 0, 0), (0, 7, 0, 0), (7, 0, 0, 0), (0, 8, 0, 0), (8, 0, 0, 0), (0, 9, 0, 0), (9, 0, 0, 0), (2, 5, 1, 0), (5, 2, 1, 0), (4, 5, 2, 0), (5, 4, 2, 0), (5, 6, 3, 0), (6, 5, 3, 0), (5, 8, 4, 0), (8, 5, 4, 0)];
        expected_pairs_for_0.sort();
        assert_eq!(pairs_for_0, expected_pairs_for_0);

        // Test case for 1
        let mut pairs_for_1 = find_inverse_multiplication_pairs(81);
        pairs_for_1.sort();
        let mut expected_pairs_for_1 = vec![(1, 1, 0, 1), (3, 7, 2, 1), (7, 3, 2, 1), (9, 9, 8, 1)];
        expected_pairs_for_1.sort();
        assert_eq!(pairs_for_1, expected_pairs_for_1);
    }
}