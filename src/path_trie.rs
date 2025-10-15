//! Generic path trie for efficient storage and querying of sequences
//!
//! This module provides a trie (prefix tree) implementation that can store
//! paths as sequences of any hashable components (NodeId, String labels, etc.)

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::Hash;

/// A node in the trie structure
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrieNode<K, V> {
    /// Value stored at this exact path (if any)
    pub value: Option<V>,
    /// Children keyed by path component
    pub children: HashMap<K, Box<TrieNode<K, V>>>,
}

impl<K, V> TrieNode<K, V> {
    /// Create new empty trie node
    pub fn new() -> Self {
        Self {
            value: None,
            children: HashMap::new(),
        }
    }

    /// Check if this node has a value
    pub fn has_value(&self) -> bool {
        self.value.is_some()
    }

    /// Get number of direct children
    pub fn child_count(&self) -> usize {
        self.children.len()
    }

    /// Check if this is a leaf node (no children)
    pub fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }
}

impl<K, V> Default for TrieNode<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

/// High-performance trie for storing and querying path sequences
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PathTrie<K, V> {
    root: TrieNode<K, V>,
    size: usize,
}

impl<K, V> Default for PathTrie<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V> PathTrie<K, V>
where
    K: Eq + Hash + Clone,
{
    /// Create new empty trie
    pub fn new() -> Self {
        Self {
            root: TrieNode::new(),
            size: 0,
        }
    }

    /// Insert path and store value at that exact location
    pub fn insert(&mut self, path: &[K], value: V) -> Option<V> {
        let mut node = &mut self.root;
        
        for key in path {
            node = node
                .children
                .entry(key.clone())
                .or_insert_with(|| Box::new(TrieNode::new()));
        }
        
        let old_value = node.value.replace(value);
        if old_value.is_none() {
            self.size += 1;
        }
        old_value
    }

    /// Get value at exact path
    pub fn get(&self, path: &[K]) -> Option<&V> {
        let mut node = &self.root;
        
        for key in path {
            match node.children.get(key) {
                Some(child) => node = child,
                None => return None,
            }
        }
        
        node.value.as_ref()
    }

    /// Check if exact path exists with a value
    pub fn contains(&self, path: &[K]) -> bool {
        self.get(path).is_some()
    }

    /// Remove value at exact path, returns removed value if it existed
    pub fn remove(&mut self, path: &[K]) -> Option<V> {
        if path.is_empty() {
            let old = self.root.value.take();
            if old.is_some() {
                self.size -= 1;
            }
            return old;
        }

        // Navigate to parent of target node
        let mut node = &mut self.root;
        let mut ancestors = Vec::new();
        
        for (i, key) in path.iter().enumerate() {
            ancestors.push((node as *mut TrieNode<K, V>, key.clone(), i));
            match node.children.get_mut(key) {
                Some(child) => node = child,
                None => return None, // Path doesn't exist
            }
        }

        // Remove value
        let removed = node.value.take();
        if removed.is_none() {
            return None;
        }
        self.size -= 1;

        // Clean up empty nodes from bottom up
        if node.children.is_empty() {
            for (parent_ptr, key, _) in ancestors.into_iter().rev() {
                let parent = unsafe { &mut *parent_ptr };
                parent.children.remove(&key);
                
                // Stop if parent has other children or a value
                if !parent.children.is_empty() || parent.value.is_some() {
                    break;
                }
            }
        }

        removed
    }

    /// Find longest stored prefix match
    /// Returns (prefix_length, &value) for deepest prefix that has a value
    pub fn longest_prefix_match(&self, path: &[K]) -> Option<(usize, &V)> {
        let mut node = &self.root;
        let mut best: Option<(usize, &V)> = None;
        
        // Check root
        if let Some(ref v) = node.value {
            best = Some((0, v));
        }
        
        for (i, key) in path.iter().enumerate() {
            match node.children.get(key) {
                Some(child) => {
                    node = child;
                    if let Some(ref v) = node.value {
                        best = Some((i + 1, v));
                    }
                }
                None => break,
            }
        }
        
        best
    }

    /// Collect all paths with values under given prefix
    pub fn collect_with_prefix(&self, prefix: &[K]) -> Vec<(Vec<K>, &V)> {
        // Navigate to prefix node
        let mut node = &self.root;
        for key in prefix {
            match node.children.get(key) {
                Some(child) => node = child,
                None => return Vec::new(),
            }
        }
        
        let mut result = Vec::new();
        let mut current_path = prefix.to_vec();
        self.collect_recursive(node, &mut current_path, &mut result);
        result
    }

    /// Recursive helper for collection
    fn collect_recursive<'a>(
        &'a self,
        node: &'a TrieNode<K, V>,
        current_path: &mut Vec<K>,
        result: &mut Vec<(Vec<K>, &'a V)>,
    ) {
        if let Some(ref value) = node.value {
            result.push((current_path.clone(), value));
        }
        
        for (key, child) in &node.children {
            current_path.push(key.clone());
            self.collect_recursive(child, current_path, result);
            current_path.pop();
        }
    }

    /// Get all paths (as Vec<K>) stored in the trie
    pub fn paths(&self) -> Vec<Vec<K>> {
        let mut result = Vec::new();
        let mut current_path = Vec::new();
        self.collect_paths_recursive(&self.root, &mut current_path, &mut result);
        result
    }

    /// Recursive helper for path collection
    fn collect_paths_recursive(
        &self,
        node: &TrieNode<K, V>,
        current_path: &mut Vec<K>,
        result: &mut Vec<Vec<K>>,
    ) {
        if node.value.is_some() {
            result.push(current_path.clone());
        }
        
        for (key, child) in &node.children {
            current_path.push(key.clone());
            self.collect_paths_recursive(child, current_path, result);
            current_path.pop();
        }
    }

    /// Iterator over all (path, value) pairs
    pub fn iter(&self) -> TrieIterator<K, V> {
        TrieIterator::new(&self.root)
    }

    /// Get number of stored paths
    pub fn len(&self) -> usize {
        self.size
    }

    /// Check if trie is empty
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    /// Get statistics about the trie structure
    pub fn stats(&self) -> TrieStats {
        let mut stats = TrieStats::default();
        self.collect_stats(&self.root, 0, &mut stats);
        stats
    }

    /// Recursive helper for statistics collection
    fn collect_stats(&self, node: &TrieNode<K, V>, depth: usize, stats: &mut TrieStats) {
        stats.total_nodes += 1;
        stats.max_depth = stats.max_depth.max(depth);
        
        if node.value.is_some() {
            stats.value_nodes += 1;
            stats.total_depth += depth;
        }
        
        if node.children.is_empty() {
            stats.leaf_nodes += 1;
        }
        
        for child in node.children.values() {
            self.collect_stats(child, depth + 1, stats);
        }
    }
}

/// Statistics about trie structure
#[derive(Debug, Clone, Default)]
pub struct TrieStats {
    pub total_nodes: usize,
    pub value_nodes: usize,
    pub leaf_nodes: usize,
    pub max_depth: usize,
    pub total_depth: usize,
}

impl TrieStats {
    /// Average depth of value-bearing nodes
    pub fn avg_depth(&self) -> f64 {
        if self.value_nodes == 0 {
            0.0
        } else {
            self.total_depth as f64 / self.value_nodes as f64
        }
    }
}

/// Iterator over trie entries
pub struct TrieIterator<'a, K, V> {
    stack: Vec<(&'a TrieNode<K, V>, Vec<K>)>,
}

impl<'a, K, V> TrieIterator<'a, K, V> 
where
    K: Clone,
{
    fn new(root: &'a TrieNode<K, V>) -> Self {
        Self {
            stack: vec![(root, Vec::new())],
        }
    }
}

impl<'a, K, V> Iterator for TrieIterator<'a, K, V>
where
    K: Clone,
{
    type Item = (Vec<K>, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        while let Some((node, path)) = self.stack.pop() {
            // Add children to stack for future iteration
            for (key, child) in &node.children {
                let mut child_path = path.clone();
                child_path.push(key.clone());
                self.stack.push((child, child_path));
            }
            
            // Return current node if it has a value
            if let Some(ref value) = node.value {
                return Some((path, value));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_operations() {
        let mut trie = PathTrie::new();
        
        // Insert paths
        trie.insert(&[1, 2, 3], "abc");
        trie.insert(&[1, 2], "ab");
        trie.insert(&[1, 4], "ad");
        
        assert_eq!(trie.len(), 3);
        
        // Get values
        assert_eq!(trie.get(&[1, 2, 3]), Some(&"abc"));
        assert_eq!(trie.get(&[1, 2]), Some(&"ab"));
        assert_eq!(trie.get(&[1, 4]), Some(&"ad"));
        assert_eq!(trie.get(&[1, 5]), None);
        
        // Contains
        assert!(trie.contains(&[1, 2]));
        assert!(!trie.contains(&[1]));
    }

    #[test]
    fn longest_prefix_match() {
        let mut trie = PathTrie::new();
        trie.insert(&[1, 2], "12");
        trie.insert(&[1, 2, 3, 4], "1234");
        
        // Exact matches
        assert_eq!(trie.longest_prefix_match(&[1, 2]), Some((2, &"12")));
        assert_eq!(trie.longest_prefix_match(&[1, 2, 3, 4]), Some((4, &"1234")));
        
        // Prefix matches
        assert_eq!(trie.longest_prefix_match(&[1, 2, 3]), Some((2, &"12")));
        assert_eq!(trie.longest_prefix_match(&[1, 2, 3, 4, 5]), Some((4, &"1234")));
        
        // No match
        assert_eq!(trie.longest_prefix_match(&[2, 3]), None);
    }

    #[test]
    fn collect_with_prefix() {
        let mut trie = PathTrie::new();
        trie.insert(&[1, 2], "12");
        trie.insert(&[1, 2, 3], "123");
        trie.insert(&[1, 4], "14");
        trie.insert(&[2, 3], "23");
        
        let results = trie.collect_with_prefix(&[1]);
        assert_eq!(results.len(), 3);
        
        let paths: Vec<_> = results.into_iter().map(|(path, _)| path).collect();
        assert!(paths.contains(&vec![1, 2]));
        assert!(paths.contains(&vec![1, 2, 3]));
        assert!(paths.contains(&vec![1, 4]));
    }

    #[test]
    fn removal() {
        let mut trie = PathTrie::new();
        trie.insert(&[1, 2, 3], "123");
        trie.insert(&[1, 2], "12");
        
        assert_eq!(trie.len(), 2);
        
        // Remove leaf
        let removed = trie.remove(&[1, 2, 3]);
        assert_eq!(removed, Some("123"));
        assert_eq!(trie.len(), 1);
        assert!(trie.contains(&[1, 2]));
        
        // Remove remaining
        let removed = trie.remove(&[1, 2]);
        assert_eq!(removed, Some("12"));
        assert_eq!(trie.len(), 0);
        assert!(trie.is_empty());
    }

    #[test]
    fn iterator() {
        let mut trie = PathTrie::new();
        trie.insert(&[1, 2], "12");
        trie.insert(&[1, 3], "13");
        trie.insert(&[], "root");
        
        let results: Vec<_> = trie.iter().collect();
        assert_eq!(results.len(), 3);
        
        let paths: Vec<_> = results.into_iter().map(|(path, _)| path).collect();
        assert!(paths.contains(&vec![]));
        assert!(paths.contains(&vec![1, 2]));
        assert!(paths.contains(&vec![1, 3]));
    }

    #[test]
    fn stats() {
        let mut trie = PathTrie::new();
        trie.insert(&[1], "a");
        trie.insert(&[1, 2], "b");
        trie.insert(&[1, 2, 3], "c");
        
        let stats = trie.stats();
        assert_eq!(stats.value_nodes, 3);
        assert_eq!(stats.max_depth, 3);
        assert_eq!(stats.avg_depth(), 2.0); // (1+2+3)/3
    }
}