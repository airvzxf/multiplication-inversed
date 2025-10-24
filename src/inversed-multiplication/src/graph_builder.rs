use crate::multiplication_logic;
use petgraph::graph::Graph;
use petgraph::Directed;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Write;
use petgraph::dot::Dot;

pub fn build_initial_graph(last_digit: u64) -> Graph<String, u8, Directed> {
    let mut graph = Graph::<String, u8, Directed>::new();
    let mut factor_nodes = HashMap::new();
    let mut pair_nodes = HashMap::new();
    let mut added_root_edges = HashSet::new();
    let mut added_pair_factor_edges = HashSet::new(); // New: To track unique pair-to-factor edges

    let root_node = graph.add_node(format!("Digit: {}", last_digit));

    let pairs = multiplication_logic::find_inverse_multiplication_pairs(last_digit);

    for (a, b, tens, _units) in pairs {
        // Create a canonical representation for the pair to avoid duplicates like 3*5 and 5*3
        let (x, y) = if a < b { (a, b) } else { (b, a) };
        let pair_label = format!("{} * {}", x, y);

        // Get or create a central node for the multiplication pair
        let pair_node = *pair_nodes.entry(pair_label.clone()).or_insert_with(|| graph.add_node(pair_label));

        // Add edge from the root digit to the pair only if it hasn't been added before
        if added_root_edges.insert((root_node, pair_node, tens)) {
            graph.add_edge(root_node, pair_node, tens);
        }

        // Get or create nodes for each factor to avoid duplicates
        let factor_a_node = *factor_nodes.entry(a).or_insert_with(|| graph.add_node(format!("Factor: {}", a)));
        let factor_b_node = *factor_nodes.entry(b).or_insert_with(|| graph.add_node(format!("Factor: {}", b)));

        // Edges from the pair to its factors, only if they haven't been added before
        if added_pair_factor_edges.insert((pair_node, factor_a_node, tens)) {
            graph.add_edge(pair_node, factor_a_node, tens);
        }
        if added_pair_factor_edges.insert((pair_node, factor_b_node, tens)) {
            graph.add_edge(pair_node, factor_b_node, tens);
        }
    }

    graph
}

pub fn save_graph_to_dot_file(graph: &Graph<String, u8, Directed>, filename: &str) -> std::io::Result<()> {
    let mut file = File::create(filename)?;
    file.write_all(format!("{:?}", Dot::new(graph)).as_bytes())?;
    Ok(())
}
