use std::env;

mod graph_builder;
mod multiplication_logic;
use graph_builder::{build_first_digit_graph, extend_graph_for_digit_level, save_graph_to_dot_file};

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

fn print_number_in_reverse(number_str: &str) {
    println!("\nBuilding graph for number: {}", number_str);

    let mut chars_iter = number_str.chars().rev();

    // Handle the first digit (last character of the reversed string)
    let (mut graph, mut previous_level_pair_nodes) = if let Some(c) = chars_iter.next() {
        let digit = c.to_digit(10).unwrap() as u64;
        build_first_digit_graph(digit)
    } else {
        eprintln!("Error: Input number is empty.");
        return;
    };

    // Handle subsequent digits
    for c in chars_iter {
        let target_digit = c.to_digit(10).unwrap() as u8;
        previous_level_pair_nodes = extend_graph_for_digit_level(&mut graph, target_digit, &previous_level_pair_nodes);
        // break;
    }

    save_graph_to_dot_file(&graph, "graph.dot").expect("Failed to write DOT file");
    println!("DOT file 'graph.dot' generated successfully.");
}
