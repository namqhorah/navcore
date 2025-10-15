//! High-level utilities for storing and querying graph paths using tries
//!
//! This module bridges arena graphs and path tries, providing convenient
//! utilities for storing discovered paths and converting between NodeId
//! sequences and edge-label sequences.

use crate::{Arena, EdgeMeta, NodeId, PathTrie};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::hash::Hash;

/// High-level path storage combining arena graphs with tries
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PathStore<T, W = f64, L = String, V = ()> 
where
    L: Clone + Eq + Hash,
{
    /// The underlying arena graph
    pub arena: Arena<T, W, L>,
    /// Trie storing NodeId-based paths
    pub node_paths: PathTrie<NodeId, V>,
    /// Trie storing label-based paths (when edges have labels)
    pub label_paths: PathTrie<L, V>,
}

impl<T, W, L, V> Default for PathStore<T, W, L, V>
where
    L: Clone + Eq + Hash,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<T, W, L, V> PathStore<T, W, L, V>
where
    W: Clone,
    L: Clone + Eq + Hash,
{
    /// Create new empty path store
    pub fn new() -> Self {
        Self {
            arena: Arena::new(),
            node_paths: PathTrie::new(),
            label_paths: PathTrie::new(),
        }
    }

    /// Add node to arena and return NodeId
    pub fn add_node(&mut self, data: T) -> NodeId {
        self.arena.add_node(data)
    }

    /// Add edge to arena  
    pub fn add_edge(&mut self, from: NodeId, to: NodeId, meta: EdgeMeta<W, L>) -> Result<(), crate::arena::ArenaError> {
        self.arena.add_edge(from, to, meta)
    }

    /// Store a NodeId path in the node trie
    pub fn store_node_path(&mut self, path: &[NodeId], value: V) -> Option<V> {
        self.node_paths.insert(path, value)
    }

    /// Store a label path in the label trie
    pub fn store_label_path(&mut self, path: &[L], value: V) -> Option<V> {
        self.label_paths.insert(path, value)
    }

    /// Convert NodeId path to label path (if all edges have labels)
    pub fn nodeid_path_to_labels(&self, path: &[NodeId]) -> Option<Vec<L>> {
        if path.len() < 2 {
            return Some(Vec::new());
        }

        let mut labels = Vec::with_capacity(path.len() - 1);
        
        for window in path.windows(2) {
            let from = window[0];
            let to = window[1];
            
            if let Some(node) = self.arena.get_node(from) {
                if let Some(edge) = node.edge_to(to) {
                    if let Some(ref label) = edge.meta.label {
                        labels.push(label.clone());
                    } else {
                        return None; // Edge missing label
                    }
                } else {
                    return None; // Edge doesn't exist
                }
            } else {
                return None; // Node doesn't exist
            }
        }
        
        Some(labels)
    }

    /// Store NodeId path and automatically derive label path if possible
    pub fn store_path_dual(&mut self, node_path: &[NodeId], value: V) -> StoreResult<V>
    where
        V: Clone,
    {
        let node_old = self.store_node_path(node_path, value.clone());
        
        let label_old = if let Some(labels) = self.nodeid_path_to_labels(node_path) {
            self.store_label_path(&labels, value)
        } else {
            None
        };
        
        StoreResult {
            node_path_old: node_old,
            label_path_old: label_old,
        }
    }

    /// Get value by NodeId path
    pub fn get_by_nodes(&self, path: &[NodeId]) -> Option<&V> {
        self.node_paths.get(path)
    }

    /// Get value by label path
    pub fn get_by_labels(&self, path: &[L]) -> Option<&V> {
        self.label_paths.get(path)
    }

    /// Check if NodeId path exists
    pub fn contains_node_path(&self, path: &[NodeId]) -> bool {
        self.node_paths.contains(path)
    }

    /// Check if label path exists  
    pub fn contains_label_path(&self, path: &[L]) -> bool {
        self.label_paths.contains(path)
    }

    /// Find all stored paths starting from given node
    pub fn paths_from_node(&self, start: NodeId) -> Vec<(Vec<NodeId>, &V)> {
        self.node_paths.collect_with_prefix(&[start])
    }

    /// Find all stored paths with given label prefix
    pub fn paths_with_label_prefix(&self, prefix: &[L]) -> Vec<(Vec<L>, &V)> {
        self.label_paths.collect_with_prefix(prefix)
    }

    /// Get longest prefix match for NodeId path
    pub fn longest_node_prefix(&self, path: &[NodeId]) -> Option<(usize, &V)> {
        self.node_paths.longest_prefix_match(path)
    }

    /// Get longest prefix match for label path
    pub fn longest_label_prefix(&self, path: &[L]) -> Option<(usize, &V)> {
        self.label_paths.longest_prefix_match(path)
    }

    /// Get statistics about stored paths
    pub fn stats(&self) -> PathStoreStats {
        PathStoreStats {
            nodes: self.arena.len(),
            node_paths: self.node_paths.len(),
            label_paths: self.label_paths.len(),
            node_trie_stats: self.node_paths.stats(),
            label_trie_stats: self.label_paths.stats(),
        }
    }

    /// Validate consistency between arena and stored paths
    pub fn validate(&self) -> Result<(), ValidationError> {
        // Check arena consistency
        self.arena.validate().map_err(ValidationError::ArenaError)?;
        
        // Check that all stored NodeId paths use valid nodes
        for path in self.node_paths.paths() {
            for &node_id in &path {
                if node_id >= self.arena.len() {
                    return Err(ValidationError::InvalidPathNode { 
                        path: path.clone(), 
                        invalid_node: node_id 
                    });
                }
            }
            
            // Check that consecutive nodes in path are connected
            for window in path.windows(2) {
                let from = window[0];
                let to = window[1];
                
                if let Some(node) = self.arena.get_node(from) {
                    if !node.neighbors().any(|neighbor| neighbor == to) {
                        return Err(ValidationError::DisconnectedPath {
                            from,
                            to,
                            path: path.clone(),
                        });
                    }
                } else {
                    return Err(ValidationError::InvalidPathNode {
                        path: path.clone(),
                        invalid_node: from,
                    });
                }
            }
        }
        
        Ok(())
    }
}

/// Result of storing a path in both tries
#[derive(Debug)]
pub struct StoreResult<V> {
    pub node_path_old: Option<V>,
    pub label_path_old: Option<V>,
}

/// Statistics about the path store
#[derive(Debug, Clone)]
pub struct PathStoreStats {
    pub nodes: usize,
    pub node_paths: usize,
    pub label_paths: usize,
    pub node_trie_stats: crate::path_trie::TrieStats,
    pub label_trie_stats: crate::path_trie::TrieStats,
}

/// Path validation errors
#[derive(Debug, Clone)]
pub enum ValidationError {
    ArenaError(crate::arena::ArenaError),
    InvalidPathNode { path: Vec<NodeId>, invalid_node: NodeId },
    DisconnectedPath { from: NodeId, to: NodeId, path: Vec<NodeId> },
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ValidationError::ArenaError(e) => write!(f, "Arena error: {}", e),
            ValidationError::InvalidPathNode { path, invalid_node } => {
                write!(f, "Invalid node {} in path {:?}", invalid_node, path)
            }
            ValidationError::DisconnectedPath { from, to, path } => {
                write!(f, "Disconnected path: {} -> {} in {:?}", from, to, path)
            }
        }
    }
}

impl std::error::Error for ValidationError {}

/// Utility functions for path manipulation
pub fn deduplicate_paths<T: Clone + Eq + Hash>(paths: Vec<Vec<T>>) -> Vec<Vec<T>> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    
    for path in paths {
        if seen.insert(path.clone()) {
            result.push(path);
        }
    }
    
    result
}

/// Find common prefix of two paths
pub fn common_prefix<T: Eq>(path1: &[T], path2: &[T]) -> Vec<T> 
where
    T: Clone,
{
    path1.iter()
        .zip(path2.iter())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.clone())
        .collect()
}

/// Check if one path is a prefix of another
pub fn is_prefix<T: Eq>(prefix: &[T], path: &[T]) -> bool {
    prefix.len() <= path.len() && prefix.iter().zip(path.iter()).all(|(a, b)| a == b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EdgeMeta;

    #[test]
    fn basic_path_store_operations() {
        let mut store = PathStore::<&str, f64, String, i32>::new();
        
        // Build simple graph
        let n0 = store.add_node("root");
        let n1 = store.add_node("child1"); 
        let n2 = store.add_node("child2");
        
        let edge1 = EdgeMeta::new().with_label("goes_to_child1".to_string());
        let edge2 = EdgeMeta::new().with_label("goes_to_child2".to_string());
        
        store.add_edge(n0, n1, edge1).unwrap();
        store.add_edge(n1, n2, edge2).unwrap();
        
        // Store paths
        let path = vec![n0, n1, n2];
        store.store_path_dual(&path, 42);
        
        // Query by nodes
        assert_eq!(store.get_by_nodes(&path), Some(&42));
        
        // Query by labels
        let labels = vec!["goes_to_child1".to_string(), "goes_to_child2".to_string()];
        assert_eq!(store.get_by_labels(&labels), Some(&42));
        
        // Convert path
        assert_eq!(store.nodeid_path_to_labels(&path), Some(labels));
    }

    #[test] 
    fn path_validation() {
        let mut store = PathStore::<&str>::new();
        
        let n0 = store.add_node("a");
        let n1 = store.add_node("b");
        let n2 = store.add_node("c");
        
        // Connect n0->n1 but not n1->n2
        store.add_edge(n0, n1, EdgeMeta::new()).unwrap();
        
        // Store valid path
        store.store_node_path(&[n0, n1], ());
        
        // Store invalid path (disconnected)
        store.store_node_path(&[n1, n2], ());
        
        // Validation should fail
        let result = store.validate();
        assert!(result.is_err());
    }

    #[test]
    fn prefix_utilities() {
        let path1 = vec![1, 2, 3, 4];
        let path2 = vec![1, 2, 5, 6];
        let prefix = vec![1, 2];
        
        assert_eq!(common_prefix(&path1, &path2), prefix);
        assert!(is_prefix(&prefix, &path1));
        assert!(is_prefix(&prefix, &path2));
        assert!(!is_prefix(&path1, &prefix));
    }

    #[test]
    fn deduplication() {
        let paths = vec![
            vec![1, 2, 3],
            vec![1, 2, 4],
            vec![1, 2, 3], // duplicate
            vec![2, 3, 4],
        ];
        
        let deduped = deduplicate_paths(paths);
        assert_eq!(deduped.len(), 3);
        assert!(deduped.contains(&vec![1, 2, 3]));
        assert!(deduped.contains(&vec![1, 2, 4]));
        assert!(deduped.contains(&vec![2, 3, 4]));
    }

    #[test]
    fn longest_prefix_queries() {
        let mut store = PathStore::<&str>::new();
        
        let n0 = store.add_node("root");
        let n1 = store.add_node("a");
        let n2 = store.add_node("b");
        let n3 = store.add_node("c");
        
        store.add_edge(n0, n1, EdgeMeta::new()).unwrap();
        store.add_edge(n1, n2, EdgeMeta::new()).unwrap();
        store.add_edge(n2, n3, EdgeMeta::new()).unwrap();
        
        // Store intermediate paths
        store.store_node_path(&[n0, n1], 1);
        store.store_node_path(&[n0, n1, n2, n3], 2);
        
        // Query longer path
        let query_path = vec![n0, n1, n2];
        let result = store.longest_node_prefix(&query_path);
        assert_eq!(result, Some((2, &1))); // Matches [n0, n1] with value 1
    }
}