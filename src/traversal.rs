//! Graph traversal algorithms that collect paths for storage in tries
//!
//! This module provides BFS, DFS, and other traversal algorithms that
//! discover paths in the arena graph and can automatically store them
//! in path tries for efficient querying.

use crate::{Arena, NodeId, PathStore};
use std::collections::{HashSet, VecDeque};
use std::hash::Hash;

/// Trait for path collection strategies
pub trait PathCollector<T, W, L, V>
where
    L: Clone + Eq + Hash,
{
    /// Collect paths from a start node up to maximum depth/length
    fn collect_paths(
        &self,
        arena: &Arena<T, W, L>,
        start: NodeId,
        max_depth: usize,
    ) -> Vec<Vec<NodeId>>;
    
    /// Collect and store paths in a path store
    fn collect_and_store(
        &self,
        store: &mut PathStore<T, W, L, V>,
        start: NodeId,
        max_depth: usize,
        value_fn: impl Fn(&[NodeId]) -> V,
    ) where
        V: Clone,
    {
        let paths = self.collect_paths(&store.arena, start, max_depth);
        for path in paths {
            let value = value_fn(&path);
            store.store_path_dual(&path, value);
        }
    }
}

/// Breadth-First Search path collector
#[derive(Debug, Clone)]
pub struct BfsCollector {
    /// Whether to collect only simple paths (no repeated nodes)
    pub simple_paths_only: bool,
    /// Maximum number of paths to collect (0 = unlimited)
    pub max_paths: usize,
}

impl Default for BfsCollector {
    fn default() -> Self {
        Self {
            simple_paths_only: true,
            max_paths: 1000,
        }
    }
}

impl BfsCollector {
    /// Create new BFS collector with default settings
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Set whether to collect only simple paths
    pub fn simple_paths_only(mut self, simple: bool) -> Self {
        self.simple_paths_only = simple;
        self
    }
    
    /// Set maximum number of paths to collect
    pub fn max_paths(mut self, max: usize) -> Self {
        self.max_paths = max;
        self
    }
}

impl<T, W, L, V> PathCollector<T, W, L, V> for BfsCollector
where
    W: Clone,
    L: Clone + Eq + Hash,
{
    fn collect_paths(
        &self,
        arena: &Arena<T, W, L>,
        start: NodeId,
        max_depth: usize,
    ) -> Vec<Vec<NodeId>> {
        let mut paths = Vec::new();
        let mut queue = VecDeque::new();
        
        // Start with single-node path
        queue.push_back(vec![start]);
        
        while let Some(current_path) = queue.pop_front() {
            if paths.len() >= self.max_paths && self.max_paths > 0 {
                break;
            }
            
            // Always add current path (including single nodes)
            paths.push(current_path.clone());
            
            // Continue if we haven't reached max depth
            if current_path.len() <= max_depth {
                let current_node = *current_path.last().unwrap();
                
                if let Some(edges) = arena.neighbors(current_node) {
                    for edge in edges {
                        let next_node = edge.to;
                        
                        // Skip if creating cycle and we want simple paths only
                        if self.simple_paths_only && current_path.contains(&next_node) {
                            continue;
                        }
                        
                        let mut new_path = current_path.clone();
                        new_path.push(next_node);
                        queue.push_back(new_path);
                    }
                }
            }
        }
        
        paths
    }
}

/// Depth-First Search path collector
#[derive(Debug, Clone)]
pub struct DfsCollector {
    /// Whether to collect only simple paths (no repeated nodes)
    pub simple_paths_only: bool,
    /// Maximum number of paths to collect (0 = unlimited)
    pub max_paths: usize,
    /// Whether to randomize traversal order
    pub randomize: bool,
}

impl Default for DfsCollector {
    fn default() -> Self {
        Self {
            simple_paths_only: true,
            max_paths: 1000,
            randomize: false,
        }
    }
}

impl DfsCollector {
    /// Create new DFS collector with default settings
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Set whether to collect only simple paths
    pub fn simple_paths_only(mut self, simple: bool) -> Self {
        self.simple_paths_only = simple;
        self
    }
    
    /// Set maximum number of paths to collect
    pub fn max_paths(mut self, max: usize) -> Self {
        self.max_paths = max;
        self
    }
    
    /// Set whether to randomize traversal order
    pub fn randomize(mut self, randomize: bool) -> Self {
        self.randomize = randomize;
        self
    }
}

impl<T, W, L, V> PathCollector<T, W, L, V> for DfsCollector
where
    W: Clone,
    L: Clone + Eq + Hash,
{
    fn collect_paths(
        &self,
        arena: &Arena<T, W, L>,
        start: NodeId,
        max_depth: usize,
    ) -> Vec<Vec<NodeId>> {
        let mut paths = Vec::new();
        let mut visited = if self.simple_paths_only {
            Some(HashSet::new())
        } else {
            None
        };
        
        self.dfs_recursive(
            arena,
            vec![start],
            max_depth,
            &mut paths,
            &mut visited,
        );
        
        paths
    }
}

impl DfsCollector {
    fn dfs_recursive<T, W, L>(
        &self,
        arena: &Arena<T, W, L>,
        current_path: Vec<NodeId>,
        remaining_depth: usize,
        paths: &mut Vec<Vec<NodeId>>,
        visited: &mut Option<HashSet<NodeId>>,
    ) where
        W: Clone,
        L: Clone,
    {
        if paths.len() >= self.max_paths && self.max_paths > 0 {
            return;
        }
        
        // Add current path
        paths.push(current_path.clone());
        
        if remaining_depth == 0 {
            return;
        }
        
        let current_node = *current_path.last().unwrap();
        
        if let Some(edges) = arena.neighbors(current_node) {
            let mut neighbors: Vec<_> = edges.iter().map(|e| e.to).collect();
            
            if self.randomize {
                use std::collections::hash_map::DefaultHasher;
                use std::hash::{Hash, Hasher};
                
                // Simple deterministic shuffle based on current path
                let mut hasher = DefaultHasher::new();
                current_path.hash(&mut hasher);
                let seed = hasher.finish();
                neighbors.sort_by_key(|&n| {
                    let mut h = DefaultHasher::new();
                    (seed, n).hash(&mut h);
                    h.finish()
                });
            }
            
            for next_node in neighbors {
                // Skip if creating cycle and we want simple paths only
                if self.simple_paths_only && current_path.contains(&next_node) {
                    continue;
                }
                
                if let Some(ref mut visited_set) = visited {
                    if visited_set.contains(&next_node) {
                        continue;
                    }
                    visited_set.insert(next_node);
                }
                
                let mut new_path = current_path.clone();
                new_path.push(next_node);
                
                self.dfs_recursive(arena, new_path, remaining_depth - 1, paths, visited);
                
                if let Some(ref mut visited_set) = visited {
                    visited_set.remove(&next_node);
                }
            }
        }
    }
}

/// A* path collector that finds optimal paths to target nodes
#[derive(Debug, Clone)]
pub struct AStarCollector {
    /// Target nodes to find paths to
    pub targets: Vec<NodeId>,
    /// Maximum number of paths per target
    pub max_paths_per_target: usize,
}

impl AStarCollector {
    /// Create new A* collector for given targets
    pub fn new(targets: Vec<NodeId>) -> Self {
        Self {
            targets,
            max_paths_per_target: 1,
        }
    }
    
    /// Set maximum paths per target
    pub fn max_paths_per_target(mut self, max: usize) -> Self {
        self.max_paths_per_target = max;
        self
    }
}

impl<T, W, L, V> PathCollector<T, W, L, V> for AStarCollector
where
    W: Clone + PartialOrd + Default,
    L: Clone + Eq + Hash,
{
    fn collect_paths(
        &self,
        arena: &Arena<T, W, L>,
        start: NodeId,
        max_depth: usize,
    ) -> Vec<Vec<NodeId>> {
        let mut all_paths = Vec::new();
        
        for &target in &self.targets {
            let paths = self.find_paths_to_target(arena, start, target, max_depth);
            all_paths.extend(paths.into_iter().take(self.max_paths_per_target));
        }
        
        all_paths
    }
}

impl AStarCollector {
    fn find_paths_to_target<T, W, L>(
        &self,
        arena: &Arena<T, W, L>,
        start: NodeId,
        target: NodeId,
        max_depth: usize,
    ) -> Vec<Vec<NodeId>>
    where
        W: Clone + PartialOrd + Default,
        L: Clone,
    {
        // Simple Dijkstra-like search (A* without heuristic)
        use std::collections::BinaryHeap;
        use std::cmp::Reverse;
        
        #[derive(Debug, PartialEq, Eq)]
        struct State {
            cost: Reverse<usize>, // Use usize for simplicity, reverse for min-heap
            path: Vec<NodeId>,
        }
        
        impl PartialOrd for State {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }
        
        impl Ord for State {
            fn cmp(&self, other: &Self) -> std::cmp::Ordering {
                self.cost.cmp(&other.cost).then_with(|| self.path.len().cmp(&other.path.len()))
            }
        }
        
        let mut heap = BinaryHeap::new();
        let mut best_cost = std::collections::HashMap::new();
        let mut paths = Vec::new();
        
        heap.push(State {
            cost: Reverse(0),
            path: vec![start],
        });
        
        while let Some(State { cost: Reverse(cost), path }) = heap.pop() {
            if path.len() > max_depth + 1 {
                continue;
            }
            
            let current = *path.last().unwrap();
            
            // Check if we've found the target
            if current == target {
                paths.push(path.clone());
                if paths.len() >= self.max_paths_per_target {
                    break;
                }
                continue;
            }
            
            // Skip if we've seen this node with better cost
            if let Some(&prev_cost) = best_cost.get(&current) {
                if cost > prev_cost {
                    continue;
                }
            }
            best_cost.insert(current, cost);
            
            // Explore neighbors
            if let Some(edges) = arena.neighbors(current) {
                for edge in edges {
                    let next_node = edge.to;
                    
                    // Skip if already in path (avoid cycles)
                    if path.contains(&next_node) {
                        continue;
                    }
                    
                    let edge_cost = 1; // Could use edge.meta.weight if available
                    let mut new_path = path.clone();
                    new_path.push(next_node);
                    
                    heap.push(State {
                        cost: Reverse(cost + edge_cost),
                        path: new_path,
                    });
                }
            }
        }
        
        paths
    }
}

/// Convenience function to collect all simple paths from a node
pub fn collect_all_simple_paths<T, W, L>(
    arena: &Arena<T, W, L>,
    start: NodeId,
    max_depth: usize,
) -> Vec<Vec<NodeId>>
where
    W: Clone,
    L: Clone,
{
    BfsCollector::new()
        .simple_paths_only(true)
        .max_paths(0) // unlimited
        .collect_paths(arena, start, max_depth)
}

/// Convenience function to collect paths between two nodes
pub fn collect_paths_between<T, W, L>(
    arena: &Arena<T, W, L>,
    start: NodeId,
    target: NodeId,
    max_depth: usize,
) -> Vec<Vec<NodeId>>
where
    W: Clone + PartialOrd + Default,
    L: Clone + Eq + Hash,
{
    AStarCollector::new(vec![target])
        .max_paths_per_target(10)
        .collect_paths(arena, start, max_depth)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Arena, EdgeMeta};

    fn create_test_graph() -> Arena<&'static str> {
        let mut arena = Arena::new();
        
        let n0 = arena.add_node("A");
        let n1 = arena.add_node("B");
        let n2 = arena.add_node("C");
        let n3 = arena.add_node("D");
        
        // A -> B -> C
        //  \     /
        //   -> D -
        arena.add_edge(n0, n1, EdgeMeta::new()).unwrap();
        arena.add_edge(n1, n2, EdgeMeta::new()).unwrap();
        arena.add_edge(n0, n3, EdgeMeta::new()).unwrap();
        arena.add_edge(n3, n2, EdgeMeta::new()).unwrap();
        
        arena
    }

    #[test]
    fn bfs_path_collection() {
        let arena = create_test_graph();
        let collector = BfsCollector::new().max_paths(10);
        
        let paths = collector.collect_paths(&arena, 0, 3);
        
        // Should find: [0], [0,1], [0,3], [0,1,2], [0,3,2]
        assert!(paths.len() >= 4);
        assert!(paths.contains(&vec![0]));
        assert!(paths.contains(&vec![0, 1]));
        assert!(paths.contains(&vec![0, 3]));
        assert!(paths.contains(&vec![0, 1, 2]) || paths.contains(&vec![0, 3, 2]));
    }

    #[test]
    fn dfs_path_collection() {
        let arena = create_test_graph();
        let collector = DfsCollector::new().max_paths(10);
        
        let paths = collector.collect_paths(&arena, 0, 3);
        
        assert!(paths.len() >= 4);
        assert!(paths.contains(&vec![0]));
    }

    #[test]
    fn astar_path_to_target() {
        let arena = create_test_graph();
        let collector = AStarCollector::new(vec![2]).max_paths_per_target(5);
        
        let paths = collector.collect_paths(&arena, 0, 5);
        
        // Should find paths from 0 to 2
        assert!(!paths.is_empty());
        for path in &paths {
            assert_eq!(path[0], 0);
            assert_eq!(*path.last().unwrap(), 2);
        }
    }

    #[test]
    fn convenience_functions() {
        let arena = create_test_graph();
        
        let all_paths = collect_all_simple_paths(&arena, 0, 3);
        assert!(!all_paths.is_empty());
        
        let paths_between = collect_paths_between(&arena, 0, 2, 5);
        assert!(!paths_between.is_empty());
        for path in &paths_between {
            assert_eq!(path[0], 0);
            assert_eq!(*path.last().unwrap(), 2);
        }
    }

    #[test]
    fn path_collector_with_store() {
        let mut store = PathStore::<&str>::new();
        
        let n0 = store.add_node("A");
        let n1 = store.add_node("B");
        let n2 = store.add_node("C");
        
        store.add_edge(n0, n1, EdgeMeta::new()).unwrap();
        store.add_edge(n1, n2, EdgeMeta::new()).unwrap();
        
        let collector = BfsCollector::new().max_paths(5);
        collector.collect_and_store(&mut store, n0, 3, |path| path.len());
        
        // Check that paths were stored
        assert!(store.contains_node_path(&[n0]));
        assert!(store.contains_node_path(&[n0, n1]));
        assert!(store.contains_node_path(&[n0, n1, n2]));
        
        // Check values
        assert_eq!(store.get_by_nodes(&[n0]), Some(&1));
        assert_eq!(store.get_by_nodes(&[n0, n1, n2]), Some(&3));
    }
}