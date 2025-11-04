use crate::graph_builder::EdgeWeight;
use petgraph::graph::{Graph, NodeIndex};
use petgraph::{Directed, Incoming};
use std::collections::HashSet;

pub fn save_graph_to_csv_file(
    _graph: &Graph<String, EdgeWeight, Directed>,
    csv_filename: &str,
) -> std::io::Result<()> {
    let mut multiplication_paths: Vec<Vec<String>> = Vec::new();

    // Find all "Product" nodes, which are the end points of our paths.
    for node_index in _graph.node_indices() {
        if _graph[node_index].starts_with("Product:") {
            let mut current_path_indices: Vec<NodeIndex> = Vec::new();
            let mut current_node: NodeIndex = node_index;

            // Traverse backwards from the "Product" node to the root.
            loop {
                current_path_indices.push(current_node);
                // Follow the first incoming edge. In our graph, each node should only have one parent.
                if let Some(neighbor_index) =
                    _graph.neighbors_directed(current_node, Incoming).next()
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
                .map(|&idx| _graph[idx].clone())
                .filter(|weight| weight.contains('*'))
                .collect();

            if !current_multiplication_path.is_empty() {
                multiplication_paths.push(current_multiplication_path);
            }
        }
    }

    multiplication_paths.sort();
    multiplication_paths.dedup();

    let mut final_factors: HashSet<(u64, u64)> = HashSet::new();
    for path in multiplication_paths {
        let reconstructed: Vec<(u64, u64)> =
            crate::factor_reconstruction::reconstruct_factors(&path);
        final_factors.extend(reconstructed);
    }

    let mut sorted_factors: Vec<(u64, u64)> = final_factors.into_iter().collect();
    sorted_factors.sort();

    let mut wtr: csv::Writer<std::fs::File> = csv::Writer::from_path(csv_filename)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

    wtr.write_record(&["Multiplier", "Multiplicand", "Product"])
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

    if sorted_factors.is_empty() {
        println!("No factors found to write to CSV.");
    } else {
        for (factor1, factor2) in sorted_factors {
            let product: u64 = factor1 * factor2;
            wtr.write_record(&[
                factor1.to_string(),
                factor2.to_string(),
                product.to_string(),
            ])
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        }
    }

    wtr.flush()?;

    println!("CSV file '{}' generated successfully.", csv_filename);
    Ok(())
}
