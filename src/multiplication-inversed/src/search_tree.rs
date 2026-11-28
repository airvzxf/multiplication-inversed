// SPDX-License-Identifier: AGPL-3.0-or-later
//! The lifting search as a tree, to look at it (DOT) or study it (CSV).
//!
//! Only useful for small numbers: the tree has about `0.4·√N` nodes in its
//! widest level, so it is built with a node limit.

use crate::lifting::{Candidate, Lifter};
use petgraph::Direction;
use petgraph::graph::{DiGraph, NodeIndex};
use std::collections::{HashSet, VecDeque};

/// A node of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeNode {
    /// The candidate this node holds.
    pub candidate: Candidate,
    /// `Some((A, B))` when `A` divides `N` at this node.
    pub completed: Option<(u128, u128)>,
}

/// The search tree and the nodes that lead to a factor pair.
#[derive(Debug, Clone)]
pub struct SearchTree {
    /// The tree; edges go from a level to the next one.
    pub graph: DiGraph<TreeNode, ()>,
    /// The root (no digit fixed).
    pub root: NodeIndex,
    /// Nodes on a path from the root to a completed pair.
    pub success: HashSet<NodeIndex>,
    /// `true` when the tree was cut at the node limit.
    pub truncated: bool,
    /// The base used for the digits.
    pub base: u32,
    /// The number being factored.
    pub number: u128,
}

impl SearchTree {
    /// Builds the tree level by level, stopping after `max_nodes` nodes.
    #[must_use]
    pub fn build(lifter: &Lifter, max_nodes: usize) -> Self {
        let mut graph: DiGraph<TreeNode, ()> = DiGraph::new();
        let root: NodeIndex = graph.add_node(TreeNode {
            candidate: lifter.root(),
            completed: None,
        });
        let mut queue: VecDeque<NodeIndex> = VecDeque::from([root]);
        let mut truncated: bool = false;

        'outer: while let Some(parent) = queue.pop_front() {
            let candidate: Candidate = graph[parent].candidate;
            for child in lifter.children(&candidate) {
                if graph.node_count() >= max_nodes {
                    truncated = true;
                    break 'outer;
                }
                let node: NodeIndex = graph.add_node(TreeNode {
                    candidate: child,
                    completed: lifter.completed_pair(&child),
                });
                graph.add_edge(parent, node, ());
                queue.push_back(node);
            }
        }

        let success: HashSet<NodeIndex> = success_nodes(&graph);
        Self {
            graph,
            root,
            success,
            truncated,
            base: lifter.base(),
            number: lifter.number(),
        }
    }

    /// The tree with only the nodes that lead to a factor pair.
    #[must_use]
    pub fn success_only(&self) -> Self {
        let graph: DiGraph<TreeNode, ()> = self.graph.filter_map(
            |index, node| {
                (index == self.root || self.success.contains(&index)).then(|| node.clone())
            },
            |_, edge| {
                let _: () = *edge;
                Some(())
            },
        );
        let root: NodeIndex = graph
            .node_indices()
            .find(|&i| graph[i].candidate.level == 0)
            .unwrap_or_default();
        let success: HashSet<NodeIndex> = graph.node_indices().collect();
        Self {
            graph,
            root,
            success,
            truncated: self.truncated,
            base: self.base,
            number: self.number,
        }
    }

    /// The pairs completed inside the tree, sorted and without duplicates.
    #[must_use]
    pub fn pairs(&self) -> Vec<(u128, u128)> {
        let mut pairs: Vec<(u128, u128)> = self
            .graph
            .node_weights()
            .filter_map(|node| node.completed)
            .collect();
        pairs.sort_unstable();
        pairs.dedup();
        pairs
    }
}

/// Every node that is a completed pair or an ancestor of one.
fn success_nodes(graph: &DiGraph<TreeNode, ()>) -> HashSet<NodeIndex> {
    let mut success: HashSet<NodeIndex> = HashSet::new();
    for start in graph.node_indices() {
        if graph[start].completed.is_none() {
            continue;
        }
        let mut current: Option<NodeIndex> = Some(start);
        while let Some(node) = current {
            if !success.insert(node) {
                break;
            }
            current = graph.neighbors_directed(node, Direction::Incoming).next();
        }
    }
    success
}

/// `value` written with exactly `width` digits in `base` (leading zeros kept).
#[must_use]
pub fn format_digits(mut value: u128, base: u32, width: u32) -> String {
    let base: u128 = u128::from(base);
    let mut digits: Vec<char> = Vec::with_capacity(width as usize);
    for _ in 0..width {
        let digit: Option<char> = u32::try_from(value % base)
            .ok()
            .and_then(|digit: u32| char::from_digit(digit, 36));
        digits.push(digit.unwrap_or('?'));
        value /= base;
    }
    digits.iter().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_finds_the_same_pairs() {
        let lifter: Lifter = Lifter::new(8633, 10).unwrap();
        let tree: SearchTree = SearchTree::build(&lifter, 100_000);
        assert!(!tree.truncated);
        assert_eq!(tree.pairs(), lifter.run().pairs);
    }

    #[test]
    fn success_path_reaches_the_root() {
        let lifter: Lifter = Lifter::new(221, 10).unwrap();
        let tree: SearchTree = SearchTree::build(&lifter, 10_000).success_only();
        assert_eq!(tree.pairs(), vec![(13, 17)]);
        assert_eq!(tree.graph[tree.root].candidate.level, 0);
        // Root, then 3·7 (units), then 13·17 (tens); no 013·017 repeat.
        let path: Vec<(u128, u128)> = tree
            .graph
            .node_weights()
            .map(|n| (n.candidate.a, n.candidate.b))
            .collect();
        assert_eq!(path, vec![(0, 0), (3, 7), (13, 17)]);
    }

    #[test]
    fn success_only_keeps_the_root_when_there_is_no_pair() {
        let lifter: Lifter = Lifter::new(7, 10).unwrap();
        let tree: SearchTree = SearchTree::build(&lifter, 1_000).success_only();
        assert_eq!(tree.graph.node_count(), 1);
        assert_eq!(tree.graph[tree.root].candidate.level, 0);
        assert_eq!(tree.pairs(), Vec::<(u128, u128)>::new());
    }

    #[test]
    fn only_the_node_that_completes_a_pair_is_marked() {
        // 100 = 2·50 = 4·25: units 2·5 and 2·0 both have A = 2, but only the
        // one whose B is 50 mod 10 completes 2·50.
        let lifter: Lifter = Lifter::new(100, 10).unwrap();
        let tree: SearchTree = SearchTree::build(&lifter, 10_000);
        for node in tree.graph.node_weights() {
            if let Some((a, b)) = node.completed {
                let c: &Candidate = &node.candidate;
                assert_eq!((c.a, c.b), (a % c.modulus, b % c.modulus), "{c:?}");
                assert!(c.a >= c.modulus / 10, "leading zero marked: {c:?}");
            }
        }
        let marked: usize = tree
            .graph
            .node_weights()
            .filter(|n| n.completed.is_some())
            .count();
        assert_eq!(marked, tree.pairs().len());
        assert_eq!(tree.pairs(), lifter.run().pairs);
    }

    #[test]
    fn tree_is_cut_at_the_limit() {
        let lifter: Lifter = Lifter::new(100_160_063, 10).unwrap();
        let tree: SearchTree = SearchTree::build(&lifter, 50);
        assert!(tree.truncated);
        assert_eq!(tree.graph.node_count(), 50);
    }

    #[test]
    fn format_digits_keeps_leading_zeros() {
        assert_eq!(format_digits(89, 10, 3), "089");
        assert_eq!(format_digits(5, 2, 4), "0101");
        assert_eq!(format_digits(35, 36, 1), "z");
    }
}
