//! Arena-based graph storage with node-aware edge metadata
//!
//! This module provides the core arena allocation system where nodes are stored
//! in a contiguous `Vec` and referenced by stable `NodeId` indices.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Stable reference to a node in the arena
pub type NodeId = usize;

/// Rich metadata stored per outgoing edge
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EdgeMeta<W = f64, L = String> {
    /// Optional weight for pathfinding algorithms
    pub weight: Option<W>,
    /// Optional label for semantic edge identification
    pub label: Option<L>,
    /// Arbitrary key-value attributes
    pub attrs: HashMap<String, String>,
}

impl<W, L> EdgeMeta<W, L> {
    /// Create new empty edge metadata
    pub fn new() -> Self {
        Self {
            weight: None,
            label: None,
            attrs: HashMap::new(),
        }
    }

    /// Set weight and return self for method chaining
    pub fn with_weight(mut self, weight: W) -> Self {
        self.weight = Some(weight);
        self
    }

    /// Set label and return self for method chaining  
    pub fn with_label(mut self, label: L) -> Self {
        self.label = Some(label);
        self
    }

    /// Add attribute and return self for method chaining
    pub fn with_attr<K, V>(mut self, key: K, value: V) -> Self
    where
        K: Into<String>,
        V: Into<String>,
    {
        self.attrs.insert(key.into(), value.into());
        self
    }
}

impl<W, L> Default for EdgeMeta<W, L> {
    fn default() -> Self {
        Self::new()
    }
}

/// An outgoing edge from a node with rich metadata
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Edge<W = f64, L = String> {
    /// Target node ID
    pub to: NodeId,
    /// Edge metadata
    pub meta: EdgeMeta<W, L>,
}

impl<W, L> Edge<W, L> {
    /// Create new edge to target with given metadata
    pub fn new(to: NodeId, meta: EdgeMeta<W, L>) -> Self {
        Self { to, meta }
    }

    /// Create edge with just a target (empty metadata)
    pub fn to(to: NodeId) -> Self {
        Self {
            to,
            meta: EdgeMeta::new(),
        }
    }
}

/// A node that stores data and is "aware" of its outgoing connections
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Node<T, W = f64, L = String> {
    /// Node payload data
    pub data: T,
    /// Outgoing edges with metadata (node awareness)
    pub outgoing: Vec<Edge<W, L>>,
    /// Incoming edge sources (for quick reverse lookups)
    pub incoming: Vec<NodeId>,
}

impl<T, W, L> Node<T, W, L> {
    /// Create new node with given data
    pub fn new(data: T) -> Self {
        Self {
            data,
            outgoing: Vec::new(),
            incoming: Vec::new(),
        }
    }

    /// Get neighbors (outgoing edge targets)
    pub fn neighbors(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.outgoing.iter().map(|e| e.to)
    }

    /// Find outgoing edges matching a predicate
    pub fn find_edges<F>(&self, predicate: F) -> impl Iterator<Item = &Edge<W, L>> + '_
    where
        F: Fn(&Edge<W, L>) -> bool,
    {
        self.outgoing.iter().filter(move |e| predicate(e))
    }

    /// Get edge to specific target
    pub fn edge_to(&self, target: NodeId) -> Option<&Edge<W, L>> {
        self.outgoing.iter().find(|e| e.to == target)
    }
}

/// Arena-based graph storage
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Arena<T, W = f64, L = String> {
    nodes: Vec<Node<T, W, L>>,
}

impl<T, W, L> Default for Arena<T, W, L> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, W, L> Arena<T, W, L>
where
    W: Clone,
    L: Clone,
{
    /// Create new empty arena
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    /// Add node and return its NodeId
    pub fn add_node(&mut self, data: T) -> NodeId {
        let id = self.nodes.len();
        self.nodes.push(Node::new(data));
        id
    }

    /// Add edge between nodes with metadata
    pub fn add_edge(&mut self, from: NodeId, to: NodeId, meta: EdgeMeta<W, L>) -> Result<(), ArenaError> {
        if from >= self.nodes.len() {
            return Err(ArenaError::InvalidNodeId(from));
        }
        if to >= self.nodes.len() {
            return Err(ArenaError::InvalidNodeId(to));
        }

        // Add outgoing edge
        self.nodes[from].outgoing.push(Edge::new(to, meta));
        
        // Track incoming edge
        self.nodes[to].incoming.push(from);
        
        Ok(())
    }

    /// Remove edge between nodes
    pub fn remove_edge(&mut self, from: NodeId, to: NodeId) -> Result<bool, ArenaError> {
        if from >= self.nodes.len() {
            return Err(ArenaError::InvalidNodeId(from));
        }
        if to >= self.nodes.len() {
            return Err(ArenaError::InvalidNodeId(to));
        }

        let removed_outgoing = {
            let outgoing = &mut self.nodes[from].outgoing;
            let old_len = outgoing.len();
            outgoing.retain(|e| e.to != to);
            old_len != outgoing.len()
        };

        if removed_outgoing {
            self.nodes[to].incoming.retain(|&x| x != from);
        }

        Ok(removed_outgoing)
    }

    /// Get node reference
    pub fn get_node(&self, id: NodeId) -> Option<&Node<T, W, L>> {
        self.nodes.get(id)
    }

    /// Get mutable node reference
    pub fn get_node_mut(&mut self, id: NodeId) -> Option<&mut Node<T, W, L>> {
        self.nodes.get_mut(id)
    }

    /// Get outgoing edges for a node
    pub fn neighbors(&self, id: NodeId) -> Option<&[Edge<W, L>]> {
        self.nodes.get(id).map(|n| n.outgoing.as_slice())
    }

    /// Get node count
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Check if arena is empty
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Iterator over all nodes with their IDs
    pub fn nodes(&self) -> impl Iterator<Item = (NodeId, &Node<T, W, L>)> {
        self.nodes.iter().enumerate()
    }

    /// Validate arena consistency (all edge targets exist)
    pub fn validate(&self) -> Result<(), ArenaError> {
        for (id, node) in self.nodes() {
            for edge in &node.outgoing {
                if edge.to >= self.len() {
                    return Err(ArenaError::InvalidEdgeTarget { from: id, to: edge.to });
                }
            }
            for &incoming in &node.incoming {
                if incoming >= self.len() {
                    return Err(ArenaError::InvalidIncomingEdge { to: id, from: incoming });
                }
            }
        }
        Ok(())
    }
}

/// Arena operation errors
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArenaError {
    InvalidNodeId(NodeId),
    InvalidEdgeTarget { from: NodeId, to: NodeId },
    InvalidIncomingEdge { to: NodeId, from: NodeId },
}

impl std::fmt::Display for ArenaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArenaError::InvalidNodeId(id) => write!(f, "Invalid node ID: {}", id),
            ArenaError::InvalidEdgeTarget { from, to } => {
                write!(f, "Invalid edge target: {} -> {}", from, to)
            }
            ArenaError::InvalidIncomingEdge { to, from } => {
                write!(f, "Invalid incoming edge: {} -> {}", from, to)
            }
        }
    }
}

impl std::error::Error for ArenaError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arena_basic_operations() {
        let mut arena = Arena::new();
        
        let n0 = arena.add_node("root");
        let n1 = arena.add_node("child");
        
        assert_eq!(n0, 0);
        assert_eq!(n1, 1);
        assert_eq!(arena.len(), 2);
        
        let meta = EdgeMeta::new()
            .with_weight(1.5)
            .with_label("test".to_string())
            .with_attr("color", "red");
            
        arena.add_edge(n0, n1, meta).unwrap();
        
        let neighbors = arena.neighbors(n0).unwrap();
        assert_eq!(neighbors.len(), 1);
        assert_eq!(neighbors[0].to, n1);
        assert_eq!(neighbors[0].meta.weight, Some(1.5));
    }

    #[test]
    fn edge_removal() {
        let mut arena = Arena::new();
        let n0 = arena.add_node("a");
        let n1 = arena.add_node("b");
        
        arena.add_edge(n0, n1, EdgeMeta::new()).unwrap();
        assert_eq!(arena.neighbors(n0).unwrap().len(), 1);
        
        let removed = arena.remove_edge(n0, n1).unwrap();
        assert!(removed);
        assert_eq!(arena.neighbors(n0).unwrap().len(), 0);
        
        let not_removed = arena.remove_edge(n0, n1).unwrap();
        assert!(!not_removed);
    }

    #[test]
    fn arena_validation() {
        let arena = Arena::<&str>::new();
        assert!(arena.validate().is_ok());
        
        // Test with valid edges added
        let mut arena = Arena::new();
        let n0 = arena.add_node("a");
        let n1 = arena.add_node("b");
        arena.add_edge(n0, n1, EdgeMeta::new()).unwrap();
        
        assert!(arena.validate().is_ok());
    }
}