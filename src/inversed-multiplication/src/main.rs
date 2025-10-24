use std::env;

mod graph_builder;
mod multiplication_logic;
use graph_builder::save_graph_to_dot_file;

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
    println!("\nGraph for the first digit:");
    if let Some(c) = number_str.chars().rev().next() {
        println!("Digit: {}", c);
        let digit = c.to_digit(10).unwrap() as u64;
        let graph = graph_builder::build_initial_graph(digit);
        save_graph_to_dot_file(&graph, "graph.dot").expect("Failed to write DOT file");
        println!("DOT file 'graph.dot' generated successfully.");
    }
}
