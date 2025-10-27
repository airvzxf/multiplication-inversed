use clap::Parser;
use std::collections::HashSet;
use petgraph::visit::EdgeRef;

mod graph_builder;
mod multiplication_logic;
mod csv_generator;

use graph_builder::{
    build_first_digit_graph, extend_graph_for_digit_level, save_graph_to_dot_file,
};
use csv_generator::{find_factors, generate_csv_content, write_csv_file};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    /// The number to process
    number: String,

    /// The name of the output file
    #[arg(short, long, default_value = "graph.dot")]
    file: String,

    /// The name of the CSV output file
    #[arg(short, long, default_value = "factors.csv")]
    csv_file: String,
}

fn main() {
    let cli = Cli::parse();

    let number_str = &cli.number;

    let number: u64 = match number_str.parse() {
        Ok(num) => num,
        Err(_) => {
            eprintln!("Error: The argument must be a positive integer.");
            std::process::exit(1);
        }
    };

    println!("The number provided is: {}", number);
    print_number_in_reverse(number_str, &cli.file);

    let factors = find_factors(number);
    let csv_content = generate_csv_content(number, &factors);
    write_csv_file(&cli.csv_file, &csv_content).expect("Failed to write CSV file");
    println!("CSV file '{}' generated successfully.", &cli.csv_file);
}

fn print_number_in_reverse(number_str: &str, filename: &str) {
    println!("\nBuilding graph for number: {}", number_str);

    let mut chars_iter = number_str.chars().rev().peekable();
    let mut successful_nodes = Vec::new();

    // Handle the first digit (last character of the reversed string)
    let (mut graph, mut previous_level_pair_nodes) = if let Some(c) = chars_iter.next() {
        let digit = c.to_digit(10).unwrap() as u64;
        let is_last_digit = chars_iter.peek().is_none();
        let (g, p, s) = build_first_digit_graph(digit, is_last_digit);
        successful_nodes.extend(s);
        (g, p)
    } else {
        eprintln!("Error: Input number is empty.");
        return;
    };

    // Handle subsequent digits
    while let Some(c) = chars_iter.next() {
        let target_digit = c.to_digit(10).unwrap() as u8;
        let is_last_digit = chars_iter.peek().is_none();
        let (next_level_nodes, new_successful_nodes) = extend_graph_for_digit_level(
            &mut graph,
            target_digit,
            &previous_level_pair_nodes,
            is_last_digit,
        );
        previous_level_pair_nodes = next_level_nodes;
        successful_nodes.extend(new_successful_nodes);
    }

    let mut success_path_nodes = HashSet::new();
    let mut success_path_edges = HashSet::new();

    for node in successful_nodes {
        let mut q = std::collections::VecDeque::new();
        q.push_back(node);
        success_path_nodes.insert(node);

        while let Some(curr) = q.pop_front() {
            for edge in graph.edges_directed(curr, petgraph::Direction::Incoming) {
                if success_path_nodes.insert(edge.source()) {
                    q.push_back(edge.source());
                }
                success_path_edges.insert(edge.id());
            }
        }
    }

    save_graph_to_dot_file(
        &graph,
        filename,
        &success_path_nodes,
        &success_path_edges,
    )
    .expect("Failed to write DOT file");
    println!("DOT file '{}' generated successfully.", filename);
}
