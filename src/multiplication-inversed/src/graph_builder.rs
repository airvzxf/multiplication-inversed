use crate::multiplication_logic;
use petgraph::Directed;
use petgraph::graph::{EdgeIndex, Graph, NodeIndex};
use petgraph::visit::EdgeRef;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs::File;
use std::io::Write;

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

pub fn build_first_digit_graph(
    last_digit: u64,
    is_last_digit: bool,
) -> (
    Graph<String, EdgeWeight, Directed>,
    Vec<(NodeIndex, u8)>,
    Vec<NodeIndex>,
) {
    let mut graph = Graph::<String, EdgeWeight, Directed>::new();
    let mut pair_nodes = HashMap::new();
    let mut added_root_edges = HashSet::new();
    let mut current_level_pair_nodes = Vec::new();
    let mut successful_nodes = Vec::new();

    let root_node = graph.add_node(format!("Digit: {}", last_digit));

    let pairs = multiplication_logic::find_inverse_multiplication_pairs(last_digit);

    for (a, b, tens, units) in pairs {
        let (x, y) = if a < b { (a, b) } else { (b, a) };
        let pair_label = format!("{} * {}", x, y);

        let pair_node = *pair_nodes
            .entry(pair_label.clone())
            .or_insert_with(|| graph.add_node(pair_label));

        if added_root_edges.insert((root_node, pair_node, tens)) {
            graph.add_edge(root_node, pair_node, EdgeWeight::NoLabel);
            current_level_pair_nodes.push((pair_node, tens));

            let full_product = (a * b) as u64;
            let full_product_node = graph.add_node(format!("Product: {}", full_product));
            graph.add_edge(pair_node, full_product_node, EdgeWeight::NoLabel);

            if is_last_digit {
                if tens == 0 && units as u64 == last_digit {
                    successful_nodes.push(full_product_node);
                }
            }
        }
    }

    (graph, current_level_pair_nodes, successful_nodes)
}

pub fn extend_graph_for_digit_level(
    graph: &mut Graph<String, EdgeWeight, Directed>,
    target_digit: u8,
    previous_level_pair_nodes: &[(NodeIndex, u8)],
    is_last_digit: bool,
) -> (Vec<(NodeIndex, u8)>, Vec<NodeIndex>) {
    let mut current_level_pair_nodes = Vec::new();
    let mut successful_nodes = Vec::new();

    for (prev_pair_node, prev_carry) in previous_level_pair_nodes {
        let mut pair_nodes = HashMap::new();
        let digit_node = graph.add_node(format!("Digit: {}", target_digit));

        graph.add_edge(*prev_pair_node, digit_node, EdgeWeight::Carry(*prev_carry));

        let pairs =
            multiplication_logic::find_multiplication_pairs_for_digit(target_digit, *prev_carry);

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

                    let pair_node = *pair_nodes
                        .entry(pair_label.clone())
                        .or_insert_with(|| graph.add_node(pair_label));

                    graph.add_edge(digit_node, pair_node, EdgeWeight::Carry(*prev_carry));
                    current_level_pair_nodes.push((pair_node, new_tens));

                    let full_product = *prev_carry as u64 + (a * b) as u64;
                    let full_product_node = graph.add_node(format!("Product: {}", full_product));
                    graph.add_edge(pair_node, full_product_node, EdgeWeight::NoLabel);

                    if is_last_digit {
                        if new_tens == 0 && full_product == target_digit as u64 {
                            successful_nodes.push(full_product_node);
                        }
                    }
                }
            }
        }
    }

    (current_level_pair_nodes, successful_nodes)
}

pub fn filter_success_graph(
    graph: &Graph<String, EdgeWeight, Directed>,
    success_nodes: &HashSet<NodeIndex>,
    success_edges: &HashSet<EdgeIndex>,
) -> Graph<String, EdgeWeight, Directed> {
    let mut filtered_graph = Graph::<String, EdgeWeight, Directed>::new();
    let mut node_map = HashMap::new();

    for node_idx in success_nodes.iter() {
        let new_node_idx = filtered_graph.add_node(graph[*node_idx].clone());
        node_map.insert(*node_idx, new_node_idx);
    }

    for edge_idx in success_edges.iter() {
        if let Some(edge_ref) = graph.edge_weight(*edge_idx) {
            let source = graph.edge_endpoints(*edge_idx).unwrap().0;
            let target = graph.edge_endpoints(*edge_idx).unwrap().1;
            if let (Some(&new_source), Some(&new_target)) =
                (node_map.get(&source), node_map.get(&target))
            {
                filtered_graph.add_edge(new_source, new_target, *edge_ref);
            }
        }
    }

    filtered_graph
}

pub fn save_graph_to_dot_file(
    graph: &Graph<String, EdgeWeight, Directed>,
    filename: &str,
    success_nodes: &HashSet<NodeIndex>,
    success_edges: &HashSet<EdgeIndex>,
    target_only: bool,
) -> std::io::Result<()> {
    let edge_styler = |_, edge: petgraph::graph::EdgeReference<EdgeWeight>| {
        let mut style = format!("label = \"{}\"", edge.weight());
        if !target_only && success_edges.contains(&edge.id()) {
            style.push_str(", color=red, penwidth=2.0");
        }
        style
    };

    let node_styler = |_, node: (NodeIndex, &String)| {
        let (node_idx, node_weight) = node;
        let mut attrs = Vec::new();
        attrs.push(format!("label = \"{}\"", node_weight));
        if !target_only && success_nodes.contains(&node_idx) {
            attrs.push("style=filled".to_string());
            attrs.push("fillcolor=lightblue".to_string());
            attrs.push("color=red".to_string());
        } else if target_only {
            attrs.push("style=filled".to_string());
            attrs.push("fillcolor=lightblue".to_string());
        }
        attrs.join(", ")
    };

    let filtered_graph_instance: Option<Graph<String, EdgeWeight, Directed>> = if target_only {
        Some(filter_success_graph(graph, success_nodes, success_edges))
    } else {
        None
    };

    let graph_to_render = if let Some(ref fg) = filtered_graph_instance {
        fg
    } else {
        graph
    };

    let dot = petgraph::dot::Dot::with_attr_getters(
        graph_to_render,
        &[], // No global graph attributes
        &edge_styler,
        &node_styler,
    );

    let mut file = File::create(filename)?;
    file.write_all(format!("{:?}", dot).as_bytes())?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_first_digit_graph_structure() {
        let (graph, pair_nodes, successful_nodes) = build_first_digit_graph(3, true);
        assert_eq!(graph.node_count(), 5);
        assert_eq!(graph.edge_count(), 4);
        assert_eq!(successful_nodes.len(), 1);

        let root_node = graph
            .externals(petgraph::Direction::Incoming)
            .next()
            .unwrap();
        assert_eq!(graph[root_node], "Digit: 3");

        let mut pair_node_labels = pair_nodes
            .iter()
            .map(|(idx, _)| graph[*idx].clone())
            .collect::<Vec<_>>();
        pair_node_labels.sort();
        assert_eq!(pair_node_labels, vec!["1 * 3", "7 * 9"]);
    }

    #[test]
    fn test_extend_graph_for_digit_level_structure() {
        let (mut graph, pair_nodes, _) = build_first_digit_graph(3, false);
        let (new_pair_nodes, successful_nodes) =
            extend_graph_for_digit_level(&mut graph, 2, &pair_nodes, true);
        assert_eq!(successful_nodes.len(), 1);

        let mut new_pair_node_labels = new_pair_nodes
            .iter()
            .map(|(idx, _)| graph[*idx].clone())
            .collect::<Vec<_>>();
        new_pair_node_labels.sort();
        assert_eq!(
            new_pair_node_labels,
            vec!["1 * 2", "3 * 4", "4 * 9", "7 * 8"]
        );
    }
}
