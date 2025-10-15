//! NavCore - Arena-based node-aware datastructure library with trie-backed path storage
//!
//! This crate provides efficient implementations of node-based data structures where
//! nodes are "aware" of their connections through rich metadata. All structures use
//! arena allocation for memory efficiency and to avoid ownership complexities.
//!
//! # Core Concepts
//!
//! - **Arena-based storage**: Nodes stored in `Vec<Node<T>>`, referenced by `NodeId = usize`
//! - **Node awareness**: Each node stores outgoing edges with rich metadata
//! - **Path compression**: Use `PathTrie` to store and query path sequences efficiently
//!
//! # Quick Example
//!
//! ```rust
//! use navcore::{Arena, EdgeMeta, PathTrie};
//!
//! // Create arena and nodes
//! let mut arena = Arena::new();
//! let root = arena.add_node("root");
//! let child = arena.add_node("child");
//!
//! // Add edge with metadata
//! let edge_meta = EdgeMeta::new().with_label("goes_to_child".to_string());
//! arena.add_edge(root, child, edge_meta);
//!
//! // Store paths in trie
//! let mut trie = PathTrie::new();
//! trie.insert(&[root, child], "path_data");
//!
//! assert!(trie.contains(&[root, child]));
//! ```

pub mod arena;
pub mod path_trie;
pub mod path_store;
pub mod traversal;
pub mod serde_support;

// Re-export main types for convenience
pub use arena::{Arena, Edge, EdgeMeta, Node, NodeId};
pub use path_trie::{PathTrie, TrieNode};
pub use path_store::PathStore;
pub use traversal::{BfsCollector, DfsCollector, PathCollector};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_integration() {
        let mut arena = Arena::new();
        let n0 = arena.add_node("root");
        let n1 = arena.add_node("child");
        
        let meta = EdgeMeta::new().with_label("test".to_string());
        arena.add_edge(n0, n1, meta);
        
        let mut trie = PathTrie::new();
        trie.insert(&[n0, n1], 42);
        
        assert_eq!(trie.get(&[n0, n1]), Some(&42));
    }
}