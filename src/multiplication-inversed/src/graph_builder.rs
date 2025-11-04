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

pub fn process_digit_level(
    graph: &mut Graph<String, EdgeWeight, Directed>,
    target_digit: u8,
    previous_level_nodes: &[(NodeIndex, u8)],
    is_last_digit: bool,
) -> (Vec<(NodeIndex, u8)>, Vec<NodeIndex>) {
    let mut current_level_pair_nodes: Vec<(NodeIndex, u8)> = Vec::new();
    let mut successful_nodes: Vec<NodeIndex> = Vec::new();

    for (prev_node, prev_carry) in previous_level_nodes {
        let mut pair_nodes_cache: HashMap<String, NodeIndex> = HashMap::new(); // Cache for newly created pair nodes in this level
        let is_initial_call: bool = graph[*prev_node].starts_with("Digit:");

        let source_node_for_pairs: NodeIndex = if is_initial_call {
            *prev_node
        } else {
            let digit_node: NodeIndex = graph.add_node(format!("Digit: {}", target_digit));
            graph.add_edge(*prev_node, digit_node, EdgeWeight::Carry(*prev_carry));
            digit_node
        };

        let pairs: Vec<(u8, u8, u8, u8)> = if is_initial_call {
            multiplication_logic::find_inverse_multiplication_pairs(target_digit as u64)
        } else {
            multiplication_logic::find_multiplication_pairs_for_digit(target_digit, *prev_carry)
        };

        // For subsequent levels, we need to filter pairs based on previous factors
        let prev_factors: Option<Vec<u8>> = if is_initial_call {
            None
        } else {
            let prev_pair_label: String = graph.node_weight(*prev_node).unwrap().clone();
            Some(
                prev_pair_label
                    .split(" * ")
                    .map(|s| s.parse::<u8>().unwrap())
                    .collect(),
            )
        };

        let mut processed_pairs: HashSet<(u8, u8)> = HashSet::new();
        for (a, b, new_tens, new_units) in pairs {
            let should_process: bool = if let Some(ref factors) = prev_factors {
                a == factors[0] || a == factors[1] || b == factors[0] || b == factors[1]
            } else {
                true // Always process for the initial call
            };

            if should_process {
                if processed_pairs.insert((a, b)) {
                    let pair_label: String = format!("{} * {}", a, b);
                    let pair_node: NodeIndex = *pair_nodes_cache
                        .entry(pair_label.clone())
                        .or_insert_with(|| graph.add_node(pair_label));

                    // Connect the source node (either root or the new digit node) to the pair node.
                    graph.add_edge(source_node_for_pairs, pair_node, EdgeWeight::NoLabel);

                    current_level_pair_nodes.push((pair_node, new_tens));

                    // Add product node for clarity
                    let full_product: u64 = *prev_carry as u64 + (a * b) as u64;
                    let product_node: NodeIndex =
                        graph.add_node(format!("Product: {}", full_product));
                    graph.add_edge(pair_node, product_node, EdgeWeight::NoLabel);

                    if is_last_digit {
                        if is_initial_call {
                            if new_tens == 0 && new_units == target_digit {
                                successful_nodes.push(product_node);
                            }
                        } else {
                            if new_tens == 0 && full_product == target_digit as u64 {
                                successful_nodes.push(product_node);
                            }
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
    let mut filtered_graph: Graph<String, EdgeWeight, Directed> =
        Graph::<String, EdgeWeight, Directed>::new();
    let mut node_map: HashMap<NodeIndex, NodeIndex> = HashMap::new();

    for node_idx in success_nodes.iter() {
        let new_node_idx: NodeIndex = filtered_graph.add_node(graph[*node_idx].clone());
        node_map.insert(*node_idx, new_node_idx);
    }

    for edge_idx in success_edges.iter() {
        if let Some(edge_ref) = graph.edge_weight(*edge_idx) {
            let source: NodeIndex = graph.edge_endpoints(*edge_idx).unwrap().0;
            let target: NodeIndex = graph.edge_endpoints(*edge_idx).unwrap().1;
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

    let dot: petgraph::dot::Dot<_> = petgraph::dot::Dot::with_attr_getters(
        graph,
        &[], // No global graph attributes
        &edge_styler,
        &node_styler,
    );

    let mut file: File = File::create(filename)?;
    file.write_all(format!("{:?}", dot).as_bytes())?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    #[test]
    fn test_process_digit_level_initial_call() {
        let mut graph = Graph::<String, EdgeWeight, Directed>::new();
        let root_node = graph.add_node("Digit: 3".to_string());
        let initial_level = vec![(root_node, 0)];

        let (pair_nodes, successful_nodes) =
            process_digit_level(&mut graph, 3, &initial_level, true);

        // Assertions for graph structure and successful nodes
        assert_eq!(graph.node_count(), 9); // Root, 4 pair nodes, 4 product nodes
        assert_eq!(graph.edge_count(), 8); // 4 edges from root to pairs, 4 from pairs to products
        assert_eq!(successful_nodes.len(), 2); // (1,3) and (3,1) for target 3

        let mut pair_node_labels = pair_nodes
            .iter()
            .map(|(idx, _)| graph[*idx].clone())
            .collect::<Vec<_>>();
        pair_node_labels.sort();
        assert_eq!(pair_node_labels, vec!["1 * 3", "3 * 1", "7 * 9", "9 * 7"]);
    }

    #[test]
    fn test_process_digit_level_subsequent_call() {
        let mut graph = Graph::<String, EdgeWeight, Directed>::new();
        let root_node = graph.add_node("Digit: 3".to_string());
        let initial_level = vec![(root_node, 0)];

        // First level call
        let (pair_nodes, _) = process_digit_level(&mut graph, 3, &initial_level, false);

        // Second level call for target digit 2
        let (new_pair_nodes, successful_nodes) =
            process_digit_level(&mut graph, 2, &pair_nodes, true);
        assert_eq!(successful_nodes.len(), 4); // Expected successful nodes for target 2

        let mut new_pair_node_labels = new_pair_nodes
            .iter()
            .map(|(idx, _)| graph[*idx].clone())
            .collect::<Vec<_>>();
        new_pair_node_labels.sort();
        new_pair_node_labels.dedup();
        assert_eq!(
            new_pair_node_labels,
            vec![
                "1 * 2", "2 * 1", "3 * 4", "4 * 3", "4 * 9", "7 * 8", "8 * 7", "9 * 4"
            ]
        );
    }

    #[test]
    fn test_process_digit_level_no_factors() {
        let mut graph = Graph::<String, EdgeWeight, Directed>::new();
        let root_node = graph.add_node("Digit: 7".to_string());
        let initial_level = vec![(root_node, 0)];

        let (pair_nodes, successful_nodes) =
            process_digit_level(&mut graph, 7, &initial_level, true);
        // For a prime number like 7, there should be no single-digit factors other than 1*7 and 7*1
        // The current logic for `find_inverse_multiplication_pairs` will return (1,7), (7,1), (3,9), (9,3)
        // and (7,1) for target 7. So, we expect nodes for these pairs.
        assert_eq!(graph.node_count(), 9); // Root, 4 pair nodes, 4 product nodes
        assert_eq!(graph.edge_count(), 8); // 4 edges from root to pairs, 4 from pairs to products
        assert_eq!(successful_nodes.len(), 2); // (1,7) and (7,1) for target 7

        let mut pair_node_labels = pair_nodes
            .iter()
            .map(|(idx, _)| graph[*idx].clone())
            .collect::<Vec<_>>();
        pair_node_labels.sort();
        assert_eq!(pair_node_labels, vec!["1 * 7", "3 * 9", "7 * 1", "9 * 3"]);
    }

    #[test]
    fn test_filter_success_graph() {
        let mut graph = Graph::<String, EdgeWeight, Directed>::new();
        let n1 = graph.add_node("A".to_string());
        let n2 = graph.add_node("B".to_string());
        let n3 = graph.add_node("C".to_string());
        let n4 = graph.add_node("D".to_string());

        let e1 = graph.add_edge(n1, n2, EdgeWeight::NoLabel);
        let e2 = graph.add_edge(n2, n3, EdgeWeight::Carry(1));
        graph.add_edge(n3, n4, EdgeWeight::NoLabel); // This edge is not part of success edges

        let success_nodes: HashSet<NodeIndex> = [n1, n2, n3].iter().cloned().collect();
        let success_edges: HashSet<EdgeIndex> = [e1, e2].iter().cloned().collect();

        let filtered_graph = filter_success_graph(&graph, &success_nodes, &success_edges);

        assert_eq!(filtered_graph.node_count(), 3);
        assert_eq!(filtered_graph.edge_count(), 2);

        // Check that only success nodes are in the filtered graph
        for node in success_nodes {
            assert!(filtered_graph.node_weights().any(|w| w == &graph[node]));
        }
        assert!(!filtered_graph.node_weights().any(|w| w == &graph[n4]));
    }

    #[test]
    fn test_save_graph_to_dot_file() {
        let mut graph = Graph::<String, EdgeWeight, Directed>::new();
        let n1 = graph.add_node("Start".to_string());
        let n2 = graph.add_node("End".to_string());
        graph.add_edge(n1, n2, EdgeWeight::NoLabel);
        let success_nodes: HashSet<NodeIndex> = [n1, n2].iter().cloned().collect();
        let success_edges: HashSet<EdgeIndex> =
            [graph.find_edge(n1, n2).unwrap()].iter().cloned().collect();
        let filename = "test_output.dot";
        let result =
            save_graph_to_dot_file(&graph, filename, &success_nodes, &success_edges, false);
        assert!(result.is_ok());
        assert!(Path::new(filename).exists());

        // Clean up the generated file
        fs::remove_file(filename).unwrap();
    }
}
