use crate::graph_builder::EdgeWeight;
use crate::graph_traversal;
use petgraph::Directed;
use petgraph::graph::Graph;
use std::collections::HashSet;

pub fn save_graph_to_csv_file(
    graph: &Graph<String, EdgeWeight, Directed>,
    csv_filename: &str,
) -> std::io::Result<()> {
    let multiplication_paths: Vec<Vec<String>> = graph_traversal::find_multiplication_paths(graph);

    let mut final_factors: HashSet<(u64, u64)> = HashSet::new();
    for path in multiplication_paths {
        let reconstructed: Vec<(u64, u64)> =
            crate::factor_reconstruction::reconstruct_factors(&path);
        final_factors.extend(reconstructed);
    }

    let mut sorted_factors: Vec<(u64, u64)> = final_factors.into_iter().collect();
    sorted_factors.sort();

    let mut wtr: csv::Writer<std::fs::File> =
        csv::Writer::from_path(csv_filename).map_err(std::io::Error::other)?;

    wtr.write_record(["Multiplier", "Multiplicand", "Product"])
        .map_err(std::io::Error::other)?;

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
            .map_err(std::io::Error::other)?;
        }
    }

    wtr.flush()?;

    println!("CSV file '{}' generated successfully.", csv_filename);
    Ok(())
}
