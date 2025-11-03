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
                pairs.push((a, b, product / 10, product % 10));
                if a != b {
                    pairs.push((b, a, product / 10, product % 10));
                }
            }
        }
    }
    pairs
}

/// Given a target digit and a carry from the previous step, this function finds pairs of single-digit numbers (a, b)
/// such that (previous_carry + a * b) results in the target_digit as its unit digit.
///
/// # Arguments
///
/// * `target_digit` - The unit digit we are trying to achieve for the current position.
/// * `previous_carry` - The carry-over from the previous multiplication step.
///
/// # Returns
///
/// A vector of tuples, where each tuple contains a pair of factors (a, b), the new carry-over (tens),
/// and the unit digit of the sum (which should be equal to target_digit).
pub fn find_multiplication_pairs_for_digit(
    target_digit: u8,
    previous_carry: u8,
) -> Vec<(u8, u8, u8, u8)> {
    let mut pairs = Vec::new();

    for a in 0..=9 {
        for b in 0..=9 {
            let product = a * b;
            let sum_with_carry = previous_carry + product;

            if sum_with_carry % 10 == target_digit {
                pairs.push((a, b, sum_with_carry / 10, sum_with_carry % 10));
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
        let mut expected_pairs_for_8 = vec![
            (1, 8, 0, 8),
            (8, 1, 0, 8),
            (2, 4, 0, 8),
            (4, 2, 0, 8),
            (2, 9, 1, 8),
            (9, 2, 1, 8),
            (3, 6, 1, 8),
            (6, 3, 1, 8),
            (4, 7, 2, 8),
            (7, 4, 2, 8),
            (6, 8, 4, 8),
            (8, 6, 4, 8),
        ];
        expected_pairs_for_8.sort();
        assert_eq!(pairs_for_8, expected_pairs_for_8);

        // Test case for 0
        let mut pairs_for_0 = find_inverse_multiplication_pairs(10);
        pairs_for_0.sort();
        let mut expected_pairs_for_0 = vec![
            (0, 0, 0, 0),
            (0, 1, 0, 0),
            (1, 0, 0, 0),
            (0, 2, 0, 0),
            (2, 0, 0, 0),
            (0, 3, 0, 0),
            (3, 0, 0, 0),
            (0, 4, 0, 0),
            (4, 0, 0, 0),
            (0, 5, 0, 0),
            (5, 0, 0, 0),
            (0, 6, 0, 0),
            (6, 0, 0, 0),
            (0, 7, 0, 0),
            (7, 0, 0, 0),
            (0, 8, 0, 0),
            (8, 0, 0, 0),
            (0, 9, 0, 0),
            (9, 0, 0, 0),
            (2, 5, 1, 0),
            (5, 2, 1, 0),
            (4, 5, 2, 0),
            (5, 4, 2, 0),
            (5, 6, 3, 0),
            (6, 5, 3, 0),
            (5, 8, 4, 0),
            (8, 5, 4, 0),
        ];
        expected_pairs_for_0.sort();
        assert_eq!(pairs_for_0, expected_pairs_for_0);

        // Test case for 1
        let mut pairs_for_1 = find_inverse_multiplication_pairs(81);
        pairs_for_1.sort();
        let mut expected_pairs_for_1 = vec![(1, 1, 0, 1), (3, 7, 2, 1), (7, 3, 2, 1), (9, 9, 8, 1)];
        expected_pairs_for_1.sort();
        assert_eq!(pairs_for_1, expected_pairs_for_1);
    }

    #[test]
    fn test_find_multiplication_pairs_for_digit() {
        // target_digit = 2, previous_carry = 0
        let mut pairs_0_2 = find_multiplication_pairs_for_digit(2, 0);
        pairs_0_2.sort();
        let mut expected_0_2 = vec![
            (1, 2, 0, 2),
            (2, 1, 0, 2),
            (2, 6, 1, 2),
            (6, 2, 1, 2),
            (3, 4, 1, 2),
            (4, 3, 1, 2),
            (4, 8, 3, 2),
            (8, 4, 3, 2),
            (6, 7, 4, 2),
            (7, 6, 4, 2),
            (8, 9, 7, 2),
            (9, 8, 7, 2),
        ];
        expected_0_2.sort();
        assert_eq!(pairs_0_2, expected_0_2);

        // target_digit = 2, previous_carry = 1 (meaning (a*b)%10 should be 1)
        let mut pairs_1_2 = find_multiplication_pairs_for_digit(2, 1);
        pairs_1_2.sort();
        let mut expected_1_2 = vec![(1, 1, 0, 2), (3, 7, 2, 2), (7, 3, 2, 2), (9, 9, 8, 2)];
        expected_1_2.sort();
        assert_eq!(pairs_1_2, expected_1_2);

        // target_digit = 2, previous_carry = 3 (meaning (a*b)%10 should be 9)
        let mut pairs_3_2 = find_multiplication_pairs_for_digit(2, 3);
        pairs_3_2.sort();
        let mut expected_3_2 = vec![(1, 9, 1, 2), (9, 1, 1, 2), (3, 3, 1, 2), (7, 7, 5, 2)];
        expected_3_2.sort();
        assert_eq!(pairs_3_2, expected_3_2);

        // target_digit = 2, previous_carry = 4 (meaning (a*b)%10 should be 8)
        let mut pairs_4_2 = find_multiplication_pairs_for_digit(2, 4);
        pairs_4_2.sort();
        let mut expected_4_2 = vec![
            (1, 8, 1, 2),
            (8, 1, 1, 2),
            (2, 4, 1, 2),
            (4, 2, 1, 2),
            (2, 9, 2, 2),
            (9, 2, 2, 2),
            (3, 6, 2, 2),
            (6, 3, 2, 2),
            (4, 7, 3, 2),
            (7, 4, 3, 2),
            (6, 8, 5, 2),
            (8, 6, 5, 2),
        ];
        expected_4_2.sort();
        assert_eq!(pairs_4_2, expected_4_2);

        // target_digit = 5, previous_carry = 15 (meaning (a*b)%10 should be 0)
        let mut pairs_15_5 = find_multiplication_pairs_for_digit(5, 15);
        pairs_15_5.sort();
        let mut expected_15_5 = vec![
            (0, 0, 1, 5),
            (0, 1, 1, 5),
            (1, 0, 1, 5),
            (0, 2, 1, 5),
            (2, 0, 1, 5),
            (0, 3, 1, 5),
            (3, 0, 1, 5),
            (0, 4, 1, 5),
            (4, 0, 1, 5),
            (0, 5, 1, 5),
            (5, 0, 1, 5),
            (0, 6, 1, 5),
            (6, 0, 1, 5),
            (0, 7, 1, 5),
            (7, 0, 1, 5),
            (0, 8, 1, 5),
            (8, 0, 1, 5),
            (0, 9, 1, 5),
            (9, 0, 1, 5),
            (2, 5, 2, 5),
            (5, 2, 2, 5),
            (4, 5, 3, 5),
            (5, 4, 3, 5),
            (5, 6, 4, 5),
            (6, 5, 4, 5),
            (5, 8, 5, 5),
            (8, 5, 5, 5),
        ];
        expected_15_5.sort();
        assert_eq!(pairs_15_5, expected_15_5);
    }
}
