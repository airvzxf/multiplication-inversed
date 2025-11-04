use petgraph::graph::{Graph, NodeIndex};
use petgraph::{Directed, Incoming};

/// Traverses the graph to find all multiplication paths ending in "Product" nodes.
/// Each path represents a sequence of multiplications that lead to a final product.
pub fn find_multiplication_paths(
    graph: &Graph<String, crate::graph_builder::EdgeWeight, Directed>,
) -> Vec<Vec<String>> {
    let mut multiplication_paths: Vec<Vec<String>> = Vec::new();

    // Find all "Product" nodes, which are the end points of our paths.
    for node_index in graph.node_indices() {
        if graph[node_index].starts_with("Product:") {
            let mut current_path_indices: Vec<NodeIndex> = Vec::new();
            let mut current_node: NodeIndex = node_index;

            // Traverse backwards from the "Product" node to the root.
            loop {
                current_path_indices.push(current_node);
                // Follow the first incoming edge. In our graph, each node should only have one parent.
                if let Some(neighbor_index) =
                    graph.neighbors_directed(current_node, Incoming).next()
                {
                    current_node = neighbor_index;
                } else {
                    break; // We've reached a root node (no incoming edges).
                }
            }

            // The path is built backwards, so we reverse it to get the correct order.
            current_path_indices.reverse();

            let current_multiplication_path: Vec<String> = current_path_indices
                .iter()
                .map(|&idx| graph[idx].clone())
                .filter(|weight| weight.contains('*'))
                .collect();

            if !current_multiplication_path.is_empty() {
                multiplication_paths.push(current_multiplication_path);
            }
        }
    }

    multiplication_paths.sort();
    multiplication_paths.dedup();
    multiplication_paths
}
