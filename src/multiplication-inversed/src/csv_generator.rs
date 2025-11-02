use std::io::Write;

pub fn find_factors(number: u64) -> Vec<(u64, u64)> {
    let mut factors = Vec::new();
    for i in 1..=(number as f64).sqrt() as u64 {
        if number % i == 0 {
            factors.push((i, number / i));
        }
    }
    factors
}

pub fn generate_csv_content(product: u64, factors: &[(u64, u64)]) -> String {
    let mut content = String::new();
    content.push_str("Multiplier,Multiplicand,Product\n");
    for &(multiplier, multiplicand) in factors {
        content.push_str(&format!("{},{},{}\n", multiplier, multiplicand, product));
    }
    content
}

pub fn write_csv_file(filename: &str, content: &str) -> std::io::Result<()> {
    let mut file = std::fs::File::create(filename)?;
    file.write_all(content.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_factors() {
        // Test with a prime number
        assert_eq!(find_factors(7), vec![(1, 7)]);

        // Test with a composite number
        assert_eq!(find_factors(12), vec![(1, 12), (2, 6), (3, 4)]);

        // Test with a perfect square
        assert_eq!(find_factors(16), vec![(1, 16), (2, 8), (4, 4)]);

        // Test with 1
        assert_eq!(find_factors(1), vec![(1, 1)]);

        // Test with 0
        assert_eq!(find_factors(0), vec![]);
    }

    #[test]
    fn test_generate_csv_content() {
        let factors = vec![(1, 12), (2, 6), (3, 4)];
        let product = 12;
        let expected_csv = "Multiplier,Multiplicand,Product\n1,12,12\n2,6,12\n3,4,12\n";
        assert_eq!(generate_csv_content(product, &factors), expected_csv);
    }

    #[test]
    fn test_generate_csv_content_empty() {
        let factors = vec![];
        let product = 0;
        let expected_csv = "Multiplier,Multiplicand,Product\n";
        assert_eq!(generate_csv_content(product, &factors), expected_csv);
    }
}
