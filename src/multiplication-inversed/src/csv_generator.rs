use crate::graph_builder::EdgeWeight;
use petgraph::graph::{Graph, NodeIndex};
use petgraph::{Directed, Incoming};
use std::collections::HashSet;
use std::str::FromStr;

/// Parses a multiplication string like "3 * 8" into a tuple of numbers.
fn parse_multiplication(s: &str) -> Option<(u64, u64)> {
    let parts: Vec<&str> = s.split('*').map(|s| s.trim()).collect();
    if parts.len() == 2 {
        let n1 = u64::from_str(parts[0]).ok()?;
        let n2 = u64::from_str(parts[1]).ok()?;
        Some((n1, n2))
    } else {
        None
    }
}

/// Reconstructs final factors from a path of multiplications.
/// A single path can result in multiple factor pairs due to ambiguity.
fn reconstruct_factors(path: &[String]) -> Vec<(u64, u64)> {
    if path.is_empty() {
        return vec![];
    }

    let mut results = HashSet::new();
    let mut initial_states = vec![];

    // Initialize with the first multiplication, considering both orders.
    if let Some((n1, n2)) = parse_multiplication(&path[0]) {
        initial_states.push((n1, n2));
        if n1 != n2 {
            initial_states.push((n2, n1));
        }
    } else {
        return vec![]; // Invalid start of path
    }

    // This list will hold all ongoing reconstructions.
    // It starts with the initial state and can grow if ambiguity is found.
    let mut reconstructions = initial_states;

    for i in 1..path.len() {
        let prev_mult = parse_multiplication(&path[i - 1]).unwrap();
        let curr_mult = parse_multiplication(&path[i]).unwrap();

        let mut next_reconstructions = vec![];

        for (global_multiplier, global_multiplicand) in &reconstructions {
            let pivot = if prev_mult.0 == curr_mult.0 || prev_mult.0 == curr_mult.1 {
                prev_mult.0
            } else {
                prev_mult.1
            };

            let prev_non_pivot = if prev_mult.0 == pivot {
                prev_mult.1
            } else {
                prev_mult.0
            };
            let new_digit = if curr_mult.0 == pivot {
                curr_mult.1
            } else {
                curr_mult.0
            };

            let mut found_path = false;

            // Standard case: Check if a global factor matches the non-pivot from the previous step.
            if *global_multiplier == prev_non_pivot {
                let new_multiplier_str = format!("{}{}", new_digit, global_multiplier);
                next_reconstructions
                    .push((new_multiplier_str.parse().unwrap(), *global_multiplicand));
                found_path = true;
            }
            if *global_multiplicand == prev_non_pivot {
                let new_multiplicand_str = format!("{}{}", new_digit, global_multiplicand);
                next_reconstructions
                    .push((*global_multiplier, new_multiplicand_str.parse().unwrap()));
                found_path = true;
            }

            // Ambiguity case: This can happen when the non-pivot is a single digit that matches a global factor,
            // or when the logic needs to handle multi-digit factors.
            if !found_path || (prev_non_pivot == pivot) {
                // Check if prev_non_pivot is part of global_multiplier
                if global_multiplier
                    .to_string()
                    .contains(&prev_non_pivot.to_string())
                {
                    let new_multiplier_str = format!("{}{}", new_digit, global_multiplier);
                    next_reconstructions
                        .push((new_multiplier_str.parse().unwrap(), *global_multiplicand));
                }
                // Check if prev_non_pivot is part of global_multiplicand
                if global_multiplicand
                    .to_string()
                    .contains(&prev_non_pivot.to_string())
                {
                    let new_multiplicand_str = format!("{}{}", new_digit, global_multiplicand);
                    next_reconstructions
                        .push((*global_multiplier, new_multiplicand_str.parse().unwrap()));
                }
            }
        }
        reconstructions = next_reconstructions.clone();
        reconstructions.sort();
        reconstructions.dedup();
    }

    for (m1, m2) in reconstructions {
        // Store both orders to handle cases like 12*20 and 20*12 as the same
        if m1 < m2 {
            results.insert((m1, m2));
        } else {
            results.insert((m2, m1));
        }
    }

    let mut sorted_results: Vec<(u64, u64)> = results.into_iter().collect();
    sorted_results.sort();
    sorted_results
}

pub fn save_graph_to_csv_file(
    _graph: &Graph<String, EdgeWeight, Directed>,
    csv_filename: &str,
) -> std::io::Result<()> {
    let mut multiplication_paths: Vec<Vec<String>> = Vec::new();

    // Find all "Product" nodes, which are the end points of our paths.
    for node_index in _graph.node_indices() {
        if _graph[node_index].starts_with("Product:") {
            let mut current_path_indices: Vec<NodeIndex> = Vec::new();
            let mut current_node = node_index;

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

    let mut final_factors = HashSet::new();
    for path in multiplication_paths {
        let reconstructed = reconstruct_factors(&path);
        final_factors.extend(reconstructed);
    }

    let mut sorted_factors: Vec<_> = final_factors.into_iter().collect();
    sorted_factors.sort();

    let mut wtr = csv::Writer::from_path(csv_filename)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

    wtr.write_record(&["Multiplier", "Multiplicand", "Product"])
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

    if sorted_factors.is_empty() {
        println!("No factors found to write to CSV.");
    } else {
        for (factor1, factor2) in sorted_factors {
            let product = factor1 * factor2;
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
