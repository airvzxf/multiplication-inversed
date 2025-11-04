use crate::graph_builder::EdgeWeight;
use petgraph::Directed;
use petgraph::graph::{EdgeIndex, Graph, NodeIndex};
use petgraph::visit::EdgeRef;
use std::collections::HashSet;
use std::fs::File;
use std::io::Write;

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
