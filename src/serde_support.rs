//! Serialization support and utilities for navcore structures
//!
//! This module provides enhanced serialization support beyond the basic
//! `#[derive(Serialize, Deserialize)]` on core structures.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::Hash;

/// Serializable representation of a complete path store
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathStoreSnapshot<T, W, L, V> 
where
    T: Serialize + for<'de> Deserialize<'de>,
    W: Serialize + for<'de> Deserialize<'de>, 
    L: Serialize + for<'de> Deserialize<'de>,
    V: Serialize + for<'de> Deserialize<'de>,
{
    /// Arena nodes with data and connectivity
    pub nodes: Vec<NodeSnapshot<T, W, L>>,
    /// Stored NodeId-based paths
    pub node_paths: Vec<(Vec<usize>, V)>,
    /// Stored label-based paths  
    pub label_paths: Vec<(Vec<L>, V)>,
    /// Metadata about the snapshot
    pub metadata: SnapshotMetadata,
}

/// Serializable node representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeSnapshot<T, W, L> {
    pub id: usize,
    pub data: T,
    pub outgoing_edges: Vec<EdgeSnapshot<W, L>>,
}

/// Serializable edge representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdgeSnapshot<W, L> {
    pub to: usize,
    pub weight: Option<W>,
    pub label: Option<L>,
    pub attrs: HashMap<String, String>,
}

/// Metadata about a snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotMetadata {
    pub created_at: String,
    pub version: String,
    pub node_count: usize,
    pub edge_count: usize,
    pub path_count: usize,
}

impl<T, W, L, V> PathStoreSnapshot<T, W, L, V>
where
    T: Serialize + for<'de> Deserialize<'de>,
    W: Serialize + for<'de> Deserialize<'de> + Clone,
    L: Serialize + for<'de> Deserialize<'de> + Clone + Eq + Hash,
    V: Serialize + for<'de> Deserialize<'de>,
{
    /// Create snapshot from PathStore
    pub fn from_path_store(store: &crate::PathStore<T, W, L, V>) -> Self {
        let mut nodes = Vec::new();
        let mut edge_count = 0;
        
        // Convert arena nodes
        for (id, node) in store.arena.nodes() {
            let outgoing_edges: Vec<_> = node.outgoing
                .iter()
                .map(|edge| {
                    edge_count += 1;
                    EdgeSnapshot {
                        to: edge.to,
                        weight: edge.meta.weight.clone(),
                        label: edge.meta.label.clone(),
                        attrs: edge.meta.attrs.clone(),
                    }
                })
                .collect();
                
            nodes.push(NodeSnapshot {
                id,
                data: node.data.clone(),
                outgoing_edges,
            });
        }
        
        // Convert node paths
        let node_paths: Vec<_> = store.node_paths
            .iter()
            .map(|(path, value)| (path, value))
            .collect();
            
        // Convert label paths  
        let label_paths: Vec<_> = store.label_paths
            .iter()
            .map(|(path, value)| (path, value))
            .collect();
            
        let path_count = node_paths.len() + label_paths.len();
        
        PathStoreSnapshot {
            nodes,
            node_paths,
            label_paths,
            metadata: SnapshotMetadata {
                created_at: chrono::Utc::now().to_rfc3339(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                node_count: store.arena.len(),
                edge_count,
                path_count,
            },
        }
    }
    
    /// Restore PathStore from snapshot
    pub fn to_path_store(&self) -> Result<crate::PathStore<T, W, L, V>, SnapshotError> {
        let mut store = crate::PathStore::new();
        
        // Validate node IDs are sequential
        for (i, node) in self.nodes.iter().enumerate() {
            if node.id != i {
                return Err(SnapshotError::InvalidNodeId { 
                    expected: i, 
                    found: node.id 
                });
            }
        }
        
        // Add nodes
        for node_snap in &self.nodes {
            let node_id = store.add_node(node_snap.data.clone());
            if node_id != node_snap.id {
                return Err(SnapshotError::NodeIdMismatch {
                    expected: node_snap.id,
                    actual: node_id,
                });
            }
        }
        
        // Add edges  
        for node_snap in &self.nodes {
            for edge_snap in &node_snap.outgoing_edges {
                if edge_snap.to >= self.nodes.len() {
                    return Err(SnapshotError::InvalidEdgeTarget {
                        from: node_snap.id,
                        to: edge_snap.to,
                    });
                }
                
                let edge_meta = crate::EdgeMeta {
                    weight: edge_snap.weight.clone(),
                    label: edge_snap.label.clone(),
                    attrs: edge_snap.attrs.clone(),
                };
                
                store.add_edge(node_snap.id, edge_snap.to, edge_meta)
                    .map_err(SnapshotError::ArenaError)?;
            }
        }
        
        // Restore node paths
        for (path, value) in &self.node_paths {
            // Validate path node IDs
            for &node_id in path {
                if node_id >= self.nodes.len() {
                    return Err(SnapshotError::InvalidPathNode { 
                        node_id,
                        max_id: self.nodes.len().saturating_sub(1),
                    });
                }
            }
            store.store_node_path(path, value.clone());
        }
        
        // Restore label paths
        for (path, value) in &self.label_paths {
            store.store_label_path(path, value.clone());
        }
        
        Ok(store)
    }
    
    /// Export to JSON string
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
    
    /// Import from JSON string
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
    
    /// Export to compact JSON (no pretty printing)
    pub fn to_json_compact(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
    
    /// Get summary statistics  
    pub fn stats(&self) -> SnapshotStats {
        let total_outgoing: usize = self.nodes.iter().map(|n| n.outgoing_edges.len()).sum();
        let labeled_edges = self.nodes.iter()
            .flat_map(|n| &n.outgoing_edges)
            .filter(|e| e.label.is_some())
            .count();
        let weighted_edges = self.nodes.iter()
            .flat_map(|n| &n.outgoing_edges)
            .filter(|e| e.weight.is_some())
            .count();
        
        SnapshotStats {
            nodes: self.nodes.len(),
            edges: total_outgoing,
            node_paths: self.node_paths.len(),
            label_paths: self.label_paths.len(),
            labeled_edges,
            weighted_edges,
        }
    }
}

/// Snapshot statistics
#[derive(Debug, Clone)]
pub struct SnapshotStats {
    pub nodes: usize,
    pub edges: usize,
    pub node_paths: usize,
    pub label_paths: usize,
    pub labeled_edges: usize,
    pub weighted_edges: usize,
}

/// Errors that can occur during snapshot operations
#[derive(Debug, Clone)]
pub enum SnapshotError {
    InvalidNodeId { expected: usize, found: usize },
    NodeIdMismatch { expected: usize, actual: usize },
    InvalidEdgeTarget { from: usize, to: usize },
    InvalidPathNode { node_id: usize, max_id: usize },
    ArenaError(crate::arena::ArenaError),
    SerializationError(String),
}

impl std::fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SnapshotError::InvalidNodeId { expected, found } => {
                write!(f, "Invalid node ID: expected {}, found {}", expected, found)
            }
            SnapshotError::NodeIdMismatch { expected, actual } => {
                write!(f, "Node ID mismatch: expected {}, got {}", expected, actual)
            }
            SnapshotError::InvalidEdgeTarget { from, to } => {
                write!(f, "Invalid edge target: {} -> {}", from, to)
            }
            SnapshotError::InvalidPathNode { node_id, max_id } => {
                write!(f, "Invalid path node {}, max valid ID is {}", node_id, max_id)
            }
            SnapshotError::ArenaError(e) => write!(f, "Arena error: {}", e),
            SnapshotError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
        }
    }
}

impl std::error::Error for SnapshotError {}

/// Utility for incremental serialization of large structures
pub struct StreamingSerializer<W: std::io::Write> {
    writer: W,
    first_item: bool,
}

impl<W: std::io::Write> StreamingSerializer<W> {
    /// Create new streaming serializer
    pub fn new(writer: W) -> Self {
        Self {
            writer,
            first_item: true,
        }
    }
    
    /// Start array
    pub fn start_array(&mut self) -> std::io::Result<()> {
        write!(self.writer, "[")?;
        self.first_item = true;
        Ok(())
    }
    
    /// End array
    pub fn end_array(&mut self) -> std::io::Result<()> {
        write!(self.writer, "]")?;
        Ok(())
    }
    
    /// Write array item
    pub fn write_item<T: Serialize>(&mut self, item: &T) -> Result<(), Box<dyn std::error::Error>> {
        if !self.first_item {
            write!(self.writer, ",")?;
        }
        self.first_item = false;
        
        let json = serde_json::to_string(item)?;
        write!(self.writer, "{}", json)?;
        Ok(())
    }
    
    /// Finish and flush
    pub fn finish(mut self) -> std::io::Result<W> {
        self.writer.flush()?;
        Ok(self.writer)
    }
}

/// Utility functions for common serialization patterns
pub mod utils {
    use super::*;
    
    /// Serialize only the arena part of a PathStore
    pub fn serialize_arena_only<T, W, L>(
        arena: &crate::Arena<T, W, L>,
    ) -> Result<String, serde_json::Error>
    where
        T: Serialize,
        W: Serialize + Clone,
        L: Serialize + Clone,
    {
        serde_json::to_string_pretty(arena)
    }
    
    /// Serialize only the trie paths  
    pub fn serialize_paths_only<K, V>(
        trie: &crate::PathTrie<K, V>,
    ) -> Result<String, serde_json::Error>
    where
        K: Serialize + Clone,
        V: Serialize,
    {
        let paths: Vec<_> = trie.iter().collect();
        serde_json::to_string_pretty(&paths)
    }
    
    /// Create a minimal snapshot with only essential data
    pub fn create_minimal_snapshot<T, W, L, V>(
        store: &crate::PathStore<T, W, L, V>,
    ) -> MinimalSnapshot<T, W, L>
    where
        T: Clone,
        W: Clone,
        L: Clone,
    {
        let nodes: Vec<_> = store.arena.nodes()
            .map(|(id, node)| MinimalNode {
                id,
                data: node.data.clone(),
                neighbors: node.neighbors().collect(),
            })
            .collect();
            
        MinimalSnapshot { nodes }
    }
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct MinimalSnapshot<T, W, L> {
        pub nodes: Vec<MinimalNode<T>>,
    }
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct MinimalNode<T> {
        pub id: usize,
        pub data: T,
        pub neighbors: Vec<usize>,
    }
}

// Add optional chrono dependency for timestamps
#[cfg(not(feature = "chrono"))]
mod chrono {
    pub struct Utc;
    impl Utc {
        pub fn now() -> DateTime {
            DateTime
        }
    }
    
    pub struct DateTime;
    impl DateTime {
        pub fn to_rfc3339(&self) -> String {
            "1970-01-01T00:00:00Z".to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EdgeMeta, PathStore};
    
    #[test]
    fn snapshot_roundtrip() {
        let mut store = PathStore::<&str, f64, String, i32>::new();
        
        let n0 = store.add_node("root");
        let n1 = store.add_node("child");
        
        let edge_meta = EdgeMeta::new()
            .with_weight(1.5)
            .with_label("test_edge".to_string());
            
        store.add_edge(n0, n1, edge_meta).unwrap();
        store.store_path_dual(&[n0, n1], 42);
        
        // Create snapshot
        let snapshot = PathStoreSnapshot::from_path_store(&store);
        
        // Restore from snapshot
        let restored = snapshot.to_path_store().unwrap();
        
        // Verify restoration
        assert_eq!(restored.arena.len(), 2);
        assert_eq!(restored.get_by_nodes(&[n0, n1]), Some(&42));
        
        let labels = vec!["test_edge".to_string()];
        assert_eq!(restored.get_by_labels(&labels), Some(&42));
    }
    
    #[test]
    fn json_serialization() {
        let mut store = PathStore::<i32>::new();
        let n0 = store.add_node(100);
        let n1 = store.add_node(200);
        
        store.add_edge(n0, n1, EdgeMeta::new()).unwrap();
        
        let snapshot = PathStoreSnapshot::from_path_store(&store);
        
        // Test JSON roundtrip
        let json = snapshot.to_json().unwrap();
        let restored_snapshot = PathStoreSnapshot::from_json(&json).unwrap();
        let restored_store = restored_snapshot.to_path_store().unwrap();
        
        assert_eq!(restored_store.arena.len(), 2);
    }
    
    #[test]
    fn snapshot_validation() {
        let mut snapshot = PathStoreSnapshot {
            nodes: vec![
                NodeSnapshot {
                    id: 0,
                    data: "a",
                    outgoing_edges: vec![EdgeSnapshot {
                        to: 999, // Invalid target
                        weight: None,
                        label: None,
                        attrs: Default::default(),
                    }],
                }
            ],
            node_paths: vec![],
            label_paths: vec![],
            metadata: SnapshotMetadata {
                created_at: "test".to_string(),
                version: "0.1.0".to_string(),
                node_count: 1,
                edge_count: 1,
                path_count: 0,
            },
        };
        
        let result = snapshot.to_path_store();
        assert!(result.is_err());
        
        match result.unwrap_err() {
            SnapshotError::InvalidEdgeTarget { from: 0, to: 999 } => {},
            other => panic!("Unexpected error: {:?}", other),
        }
    }
    
    #[test]
    fn streaming_serializer() {
        let mut output = Vec::new();
        let mut serializer = StreamingSerializer::new(&mut output);
        
        serializer.start_array().unwrap();
        serializer.write_item(&"first").unwrap();
        serializer.write_item(&"second").unwrap();
        serializer.end_array().unwrap();
        let writer = serializer.finish().unwrap();
        
        let result = String::from_utf8(output).unwrap();
        assert_eq!(result, r#["first","second"]"#);
    }
}