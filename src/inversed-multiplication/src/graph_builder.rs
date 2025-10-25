use crate::multiplication_logic;
use petgraph::graph::{Graph, NodeIndex};
use petgraph::Directed;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Write;
use petgraph::dot::Dot;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EdgeWeight {
    Carry(u8),
    NoLabel,
}

impl fmt::Display for EdgeWeight {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            EdgeWeight::Carry(c) => write!(f, "{}", c),
            EdgeWeight::NoLabel => write!(f, ""),
        }
    }
}

pub fn build_first_digit_graph(last_digit: u64) -> (Graph<String, EdgeWeight, Directed>, Vec<(NodeIndex, u8)>) {
    let mut graph = Graph::<String, EdgeWeight, Directed>::new();
    let mut pair_nodes = HashMap::new();
    let mut added_root_edges = HashSet::new();
    let mut current_level_pair_nodes = Vec::new();

    let root_node = graph.add_node(format!("Digit: {}", last_digit));

    let pairs = multiplication_logic::find_inverse_multiplication_pairs(last_digit);

    for (a, b, tens, _units) in pairs {
        let (x, y) = if a < b { (a, b) } else { (b, a) };
        let pair_label = format!("{} * {}", x, y);

        let pair_node = *pair_nodes.entry(pair_label.clone()).or_insert_with(|| graph.add_node(pair_label));

        // Store the carry (tens) for the next level, but don't label the edge visually
        if added_root_edges.insert((root_node, pair_node, tens)) {
            graph.add_edge(root_node, pair_node, EdgeWeight::NoLabel);
            current_level_pair_nodes.push((pair_node, tens)); // Store pair_node and its carry
        }
    }

    (graph, current_level_pair_nodes)
}

pub fn extend_graph_for_digit_level(
    graph: &mut Graph<String, EdgeWeight, Directed>,
    target_digit: u8,
    previous_level_pair_nodes: &[(NodeIndex, u8)],
) -> Vec<(NodeIndex, u8)> {
    let mut pair_nodes = HashMap::new();
    let mut current_level_pair_nodes = Vec::new();
    // No need for added_digit_node_edges or added_digit_to_pair_edges here
    // because each path will have its own digit_node and pair_nodes

    for (prev_pair_node, prev_carry) in previous_level_pair_nodes {
        let digit_node = graph.add_node(format!("Digit: {}", target_digit));

        // Add edge from previous pair node to the new digit node, labeled with the carry from previous step
        graph.add_edge(*prev_pair_node, digit_node, EdgeWeight::Carry(*prev_carry));

        let pairs = multiplication_logic::find_multiplication_pairs_for_digit(target_digit, *prev_carry);

        let prev_pair_label = graph.node_weight(*prev_pair_node).unwrap().clone();
        let prev_factors: Vec<u8> = prev_pair_label
            .split(" * ")
            .map(|s| s.parse::<u8>().unwrap())
            .collect();
        let prev_factor1 = prev_factors[0];
        let prev_factor2 = prev_factors[1];

        let mut processed_pairs = HashSet::new();
        for (a, b, new_tens, _new_units) in pairs {
            if a == prev_factor1 || a == prev_factor2 || b == prev_factor1 || b == prev_factor2 {
                let (x, y) = if a < b { (a, b) } else { (b, a) };
                if processed_pairs.insert((x, y)) {
                    let pair_label = format!("{} * {}", x, y);

                    let pair_node = *pair_nodes.entry(pair_label.clone()).or_insert_with(|| graph.add_node(pair_label));

                    // Add edge from the new digit node to the new pair node, weighted by the inherited carry (prev_carry)
                    graph.add_edge(digit_node, pair_node, EdgeWeight::Carry(*prev_carry));
                    current_level_pair_nodes.push((pair_node, new_tens));

                    // Add a child node for the full product (previous_carry + a * b)
                    let full_product = *prev_carry as u64 + (a * b) as u64;
                    let full_product_node = graph.add_node(format!("Full Product: {}", full_product));
                    graph.add_edge(pair_node, full_product_node, EdgeWeight::NoLabel);
                }
            }
        }
    }

    current_level_pair_nodes
}

pub fn save_graph_to_dot_file(graph: &Graph<String, EdgeWeight, Directed>, filename: &str) -> std::io::Result<()> {
    let mut file = File::create(filename)?;
    file.write_all(format!("{:?}", Dot::new(graph)).as_bytes())?;
    Ok(())
}
