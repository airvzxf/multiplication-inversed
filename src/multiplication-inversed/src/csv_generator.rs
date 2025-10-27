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

