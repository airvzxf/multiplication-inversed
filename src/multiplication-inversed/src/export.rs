// SPDX-License-Identifier: AGPL-3.0-or-later
//! Writes a [`SearchTree`] as Graphviz DOT or as CSV.

use crate::search_tree::{SearchTree, TreeNode, format_digits};
use petgraph::Direction;
use petgraph::graph::NodeIndex;
use std::fmt::Write as _;
use std::io::{self, Write};

fn node_label(tree: &SearchTree, node: &TreeNode) -> String {
    let c = &node.candidate;
    if c.level == 0 {
        return format!("N = {}\\nbase {}", tree.number, tree.base);
    }
    let a: String = format_digits(c.a, tree.base, c.level);
    let b: String = format_digits(c.b, tree.base, c.level);
    let mut label: String = format!("k={}\\n…{a} × …{b}", c.level);
    if let Some((x, y)) = node.completed {
        let _ = write!(label, "\\n{x} × {y} = {}", tree.number);
    }
    label
}

/// Writes the tree as a Graphviz DOT document.
///
/// Nodes on the way to a factor pair are filled; completed pairs are green.
///
/// # Errors
///
/// Any I/O error from `out`.
pub fn write_dot<W: Write>(tree: &SearchTree, out: &mut W) -> io::Result<()> {
    writeln!(out, "digraph lifting {{")?;
    writeln!(out, "    rankdir=TB;")?;
    writeln!(out, "    node [shape=box, fontname=\"monospace\"];")?;
    for index in tree.graph.node_indices() {
        let node: &TreeNode = &tree.graph[index];
        let label: String = node_label(tree, node);
        let style: &str = if node.completed.is_some() {
            ", style=filled, fillcolor=palegreen, color=darkgreen, penwidth=2"
        } else if tree.success.contains(&index) {
            ", style=filled, fillcolor=lightblue"
        } else {
            ""
        };
        writeln!(out, "    n{} [label=\"{label}\"{style}];", index.index())?;
    }
    for edge in tree.graph.edge_indices() {
        if let Some((from, to)) = tree.graph.edge_endpoints(edge) {
            let style: &str = if tree.success.contains(&to) {
                " [color=red, penwidth=2]"
            } else {
                ""
            };
            writeln!(out, "    n{} -> n{}{style};", from.index(), to.index())?;
        }
    }
    writeln!(out, "}}")?;
    out.flush()
}

/// Writes one row per node: id, parent, level, both residues, the carry, and flags.
///
/// # Errors
///
/// Any I/O error from `out`, including the ones the CSV writer reports.
pub fn write_csv<W: Write>(tree: &SearchTree, out: W) -> io::Result<()> {
    let mut writer: csv::Writer<W> = csv::Writer::from_writer(out);
    writer.write_record([
        "id",
        "parent",
        "level",
        "modulus",
        "a_residue",
        "b_residue",
        "carry",
        "on_success_path",
        "completed_a",
        "completed_b",
    ])?;
    for index in tree.graph.node_indices() {
        let node: &TreeNode = &tree.graph[index];
        let c = &node.candidate;
        let parent: String = tree
            .graph
            .neighbors_directed(index, Direction::Incoming)
            .next()
            .map(|p: NodeIndex| p.index().to_string())
            .unwrap_or_default();
        let (completed_a, completed_b): (String, String) = node
            .completed
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .unwrap_or_default();
        writer.write_record([
            index.index().to_string(),
            parent,
            c.level.to_string(),
            c.modulus.to_string(),
            c.a.to_string(),
            c.b.to_string(),
            c.carry.to_string(),
            tree.success.contains(&index).to_string(),
            completed_a,
            completed_b,
        ])?;
    }
    writer.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lifting::Lifter;

    fn tree() -> SearchTree {
        SearchTree::build(&Lifter::new(221, 10).unwrap(), 1_000)
    }

    /// Takes every write, then fails on flush, like a full disk.
    struct FailingFlush;

    impl Write for FailingFlush {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::other("disk full"))
        }
    }

    #[test]
    fn dot_reports_a_failed_flush() {
        let err: io::Error = write_dot(&tree(), &mut FailingFlush).unwrap_err();
        assert_eq!(err.to_string(), "disk full");
    }

    #[test]
    fn dot_is_well_formed() {
        let mut out: Vec<u8> = Vec::new();
        write_dot(&tree(), &mut out).unwrap();
        let dot: String = String::from_utf8(out).unwrap();
        assert!(dot.starts_with("digraph lifting {"));
        assert!(dot.trim_end().ends_with('}'));
        assert!(dot.contains("13 × 17 = 221"));
        // One label per node: the old exporter wrote it twice.
        for line in dot.lines().filter(|l| l.contains("[label=")) {
            assert_eq!(line.matches("label=").count(), 1, "{line}");
        }
    }

    #[test]
    fn csv_has_one_row_per_node() {
        let tree: SearchTree = tree();
        let mut out: Vec<u8> = Vec::new();
        write_csv(&tree, &mut out).unwrap();
        let text: String = String::from_utf8(out).unwrap();
        assert_eq!(text.lines().count(), tree.graph.node_count() + 1);
        assert!(text.contains(",13,17\n"));
    }

    fn csv_rows(tree: &SearchTree) -> Vec<Vec<String>> {
        let mut out: Vec<u8> = Vec::new();
        write_csv(tree, &mut out).unwrap();
        csv::Reader::from_reader(out.as_slice())
            .records()
            .map(|record| record.unwrap().iter().map(String::from).collect())
            .collect()
    }

    #[test]
    fn csv_header_names_every_column() {
        let mut out: Vec<u8> = Vec::new();
        write_csv(&tree(), &mut out).unwrap();
        let text: String = String::from_utf8(out).unwrap();
        assert_eq!(
            text.lines().next(),
            Some(
                "id,parent,level,modulus,a_residue,b_residue,carry,\
                 on_success_path,completed_a,completed_b"
            )
        );
    }

    #[test]
    fn csv_root_row_has_no_parent_and_carries_n() {
        let rows: Vec<Vec<String>> = csv_rows(&tree());
        let root: &Vec<String> = &rows[0];
        assert_eq!(root[1], "", "the root has no parent");
        assert_eq!(root[2], "0", "level");
        assert_eq!(root[3], "1", "modulus");
        assert_eq!(root[6], "221", "carry");
        assert_eq!(root[7], "true", "the root leads to the pair");
        // Every other row points at an earlier row as its parent.
        for row in &rows[1..] {
            let parent: usize = row[1].parse().unwrap();
            let id: usize = row[0].parse().unwrap();
            assert!(parent < id, "{row:?}");
        }
    }

    #[test]
    fn success_only_tree_exports_just_the_path() {
        let tree: SearchTree = tree().success_only();
        let rows: Vec<Vec<String>> = csv_rows(&tree);
        assert_eq!(rows.len(), tree.graph.node_count());
        assert!(rows.iter().all(|row| row[7] == "true"), "{rows:?}");

        let mut out: Vec<u8> = Vec::new();
        write_dot(&tree, &mut out).unwrap();
        let dot: String = String::from_utf8(out).unwrap();
        let edges: Vec<&str> = dot.lines().filter(|l| l.contains(" -> ")).collect();
        assert_eq!(edges.len(), tree.graph.node_count() - 1, "{dot}");
        assert!(edges.iter().all(|e| e.contains("color=red")), "{dot}");
        let nodes: Vec<&str> = dot.lines().filter(|l| l.contains("[label=")).collect();
        assert!(nodes.iter().all(|n| n.contains("style=filled")), "{dot}");
    }
}
