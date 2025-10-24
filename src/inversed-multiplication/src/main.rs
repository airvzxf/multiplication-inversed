use std::env;

mod multiplication_logic;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: inversed-multiplication <number>");
        std::process::exit(1);
    }

    let number_str = &args[1];

    let number: u64 = match number_str.parse() {
        Ok(num) => num,
        Err(_) => {
            eprintln!("Error: The argument must be a positive integer.");
            std::process::exit(1);
        }
    };

    println!("The number provided is: {}", number);
    print_number_in_reverse(number_str);
}

fn show_multiplication_pairs(number: u64) {
    let pairs = multiplication_logic::find_inverse_multiplication_pairs(number);

    if pairs.is_empty() {
        println!("No multiplication pairs found for the last digit of {}.", number);
    } else {
        println!("Possible multiplication pairs for the last digit ({}):", number % 10);
        for (a, b, tens, units) in pairs {
            println!("{} * {} = {}{}", a, b, tens, units);
        }
        println!(); // Add a newline for separation
    }
}

fn print_number_in_reverse(number_str: &str) {
    println!("\nDigits of the number in reverse with their pairs:");
    for c in number_str.chars().rev() {
        println!("Digit: {}", c);
        let digit = c.to_digit(10).unwrap() as u64;
        show_multiplication_pairs(digit);
    }
}