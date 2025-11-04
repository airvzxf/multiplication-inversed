use clap::Parser;

mod csv_generator;
mod dot_generator;
mod factor_reconstruction;
mod graph_builder;
mod graph_traversal;
mod multiplication_logic;

use crate::csv_generator::save_graph_to_csv_file;
use crate::dot_generator::save_graph_to_dot_file;
use crate::graph_builder::{EdgeWeight, build_graph_from_number, filter_success_graph};
use petgraph::Directed;
use petgraph::graph::Graph;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    /// The number to process
    number: String,

    /// The name for the output files
    #[arg(short, long, default_value = "factors")]
    name: String,

    /// Only output the matched factors in the DOT file
    #[arg(long)]
    target_only: bool,

    /// Generate a CSV file with the factors
    #[arg(long)]
    csv: bool,
}

fn main() {
    let cli: Cli = Cli::parse();

    let number_str: &String = &cli.number;

    let number: u64 = match number_str.parse() {
        Ok(num) => num,
        Err(_) => {
            eprintln!("Error: The argument must be a positive integer.");
            std::process::exit(1);
        }
    };

    let dot_file: String = format!("{}.dot", cli.name);
    let csv_file: Option<String> = if cli.csv {
        Some(format!("{}.csv", cli.name))
    } else {
        None
    };

    println!("The number provided is: {}", number);
    print_number_in_reverse(number_str, &dot_file, cli.target_only, csv_file.as_deref());
}

fn print_number_in_reverse(
    number_str: &str,
    filename: &str,
    target_only: bool,
    csv_filename: Option<&str>,
) {
    println!("\nBuilding graph for number: {}", number_str);
    let (graph, success_path_nodes, success_path_edges) = build_graph_from_number(number_str);
    let filtered_graph: Graph<String, EdgeWeight, Directed> = if target_only {
        filter_success_graph(&graph, &success_path_nodes, &success_path_edges)
    } else {
        graph
    };

    save_graph_to_dot_file(
        &filtered_graph,
        filename,
        &success_path_nodes,
        &success_path_edges,
        target_only,
    )
    .expect("Failed to write DOT file");
    println!("DOT file '{}' generated successfully.", filename);

    if let Some(csv_filename) = csv_filename {
        save_graph_to_csv_file(&filtered_graph, csv_filename).expect("Failed to write CSV file");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph_builder::build_graph_from_number;
    use petgraph::visit::EdgeRef;
    use std::collections::HashSet;

    #[test]
    fn test_build_graph_from_number_single_digit() {
        let (graph, success_nodes, success_edges) = build_graph_from_number("7");
        assert!(!success_nodes.is_empty());
        assert!(!success_edges.is_empty());
        // Verify that product nodes for 7 are present
        assert!(graph.node_weights().any(|w| w == "Product: 7"));
    }

    #[test]
    fn test_build_graph_from_number_two_digits() {
        let (graph, success_nodes, success_edges) = build_graph_from_number("32");
        assert!(!success_nodes.is_empty());
        assert!(!success_edges.is_empty());
        // Verify that product nodes for 32 are present
        assert!(graph.node_weights().any(|w| w == "Product: 32"));
    }

    #[test]
    fn test_build_graph_from_number_no_factors() {
        let (graph, _, _) = build_graph_from_number("19");
        // For a number like 19, there might be intermediate nodes, but no successful paths to 19 itself
        assert!(!graph.node_weights().any(|w| w == "Product: 19"));
    }

    #[test]
    fn test_build_graph_from_number_repeated_digit() {
        let (graph, success_nodes, success_edges) = build_graph_from_number("11");
        assert!(!success_nodes.is_empty());
        assert!(!success_edges.is_empty());
        assert!(graph.node_weights().any(|w| w == "Product: 11"));
    }

    #[test]
    fn test_build_graph_from_number_larger_number() {
        let (graph, success_nodes, success_edges) = build_graph_from_number("256");
        assert!(!success_nodes.is_empty());
        assert!(!success_edges.is_empty());
        // For a larger number, we should verify that the reconstructed factors are correct.
        let mut final_factors = HashSet::new();
        for node in success_nodes {
            let mut q = std::collections::VecDeque::new();
            q.push_back(vec![node]);

            while let Some(path) = q.pop_front() {
                let last_node = *path.last().unwrap();
                let predecessors: Vec<_> = graph
                    .edges_directed(last_node, petgraph::Direction::Incoming)
                    .map(|edge| edge.source())
                    .collect();

                if predecessors.is_empty() {
                    // We've reached the beginning of a path
                    let multiplication_path: Vec<String> = path
                        .iter()
                        .rev()
                        .map(|&n| graph[n].clone())
                        .filter(|w| w.contains('*'))
                        .collect();
                    if !multiplication_path.is_empty() {
                        let reconstructed =
                            factor_reconstruction::reconstruct_factors(&multiplication_path);
                        final_factors.extend(reconstructed);
                    }
                } else {
                    for predecessor in predecessors {
                        let mut new_path = path.clone();
                        new_path.push(predecessor);
                        q.push_back(new_path);
                    }
                }
            }
        }

        assert!(!final_factors.is_empty());
        assert!(final_factors.iter().any(|(a, b)| a * b == 256));
    }

    #[test]
    fn test_build_graph_from_number_zero() {
        let (graph, success_nodes, success_edges) = build_graph_from_number("0");
        assert!(!success_nodes.is_empty());
        assert!(!success_edges.is_empty());
        assert!(graph.node_weights().any(|w| w == "Product: 0"));
    }
}
