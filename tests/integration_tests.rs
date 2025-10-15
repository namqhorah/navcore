//! Integration tests for navcore crate
//!
//! These tests verify that all components work correctly together
//! and that the public API behaves as expected.

use navcore::{
    Arena, EdgeMeta, PathTrie, PathStore,
    BfsCollector, DfsCollector, AStarCollector, PathCollector,
    serde_support::PathStoreSnapshot,
};

#[test]
fn test_complete_workflow() {
    // Test the complete workflow: build graph -> collect paths -> store in trie -> query
    let mut store = PathStore::<&str, f64, String, String>::new();
    
    // Build a small social network
    let alice = store.add_node("Alice");
    let bob = store.add_node("Bob"); 
    let charlie = store.add_node("Charlie");
    let diana = store.add_node("Diana");
    
    // Add relationships with labeled edges
    store.add_edge(alice, bob, EdgeMeta::new().with_label("friend".to_string())).unwrap();
    store.add_edge(bob, charlie, EdgeMeta::new().with_label("colleague".to_string())).unwrap();
    store.add_edge(alice, diana, EdgeMeta::new().with_label("family".to_string())).unwrap();
    store.add_edge(diana, charlie, EdgeMeta::new().with_label("neighbor".to_string())).unwrap();
    
    // Collect all paths from Alice
    let collector = BfsCollector::new().max_paths(20);
    collector.collect_and_store(&mut store, alice, 3, |path| {
        format!("Path of length {}", path.len())
    });
    
    // Verify paths were stored
    assert!(store.contains_node_path(&[alice]));
    assert!(store.contains_node_path(&[alice, bob]));
    assert!(store.contains_node_path(&[alice, bob, charlie]));
    assert!(store.contains_node_path(&[alice, diana]));
    assert!(store.contains_node_path(&[alice, diana, charlie]));
    
    // Test label-based queries
    let friend_path = vec!["friend".to_string()];
    assert!(store.contains_label_path(&friend_path));
    
    let friend_colleague_path = vec!["friend".to_string(), "colleague".to_string()];
    assert!(store.contains_label_path(&friend_colleague_path));
    
    // Test longest prefix matching
    let query_path = vec![alice, bob, charlie, 999]; // 999 doesn't exist
    let (prefix_len, _) = store.longest_node_prefix(&query_path).unwrap();
    assert_eq!(prefix_len, 3); // Should match [alice, bob, charlie]
    
    // Validate store consistency
    store.validate().unwrap();
    
    println!("✅ Complete workflow test passed");
}

#[test]
fn test_path_collection_algorithms() {
    let mut arena = Arena::new();
    
    // Create a diamond-shaped graph
    // 0 -> 1 -> 3
    // |    |   /|
    // v    v  / v
    // 2 -> 3   4
    let nodes: Vec<_> = (0..5).map(|i| arena.add_node(format!("N{}", i))).collect();
    
    arena.add_edge(0, 1, EdgeMeta::new()).unwrap();
    arena.add_edge(0, 2, EdgeMeta::new()).unwrap(); 
    arena.add_edge(1, 3, EdgeMeta::new()).unwrap();
    arena.add_edge(2, 3, EdgeMeta::new()).unwrap();
    arena.add_edge(3, 4, EdgeMeta::new()).unwrap();
    
    // Test BFS collection
    let bfs_collector = BfsCollector::new();
    let bfs_paths = bfs_collector.collect_paths(&arena, 0, 3);
    assert!(!bfs_paths.is_empty());
    assert!(bfs_paths.contains(&vec![0]));
    assert!(bfs_paths.contains(&vec![0, 1])); 
    assert!(bfs_paths.contains(&vec![0, 2]));
    assert!(bfs_paths.contains(&vec![0, 1, 3]) || bfs_paths.contains(&vec![0, 2, 3]));
    
    // Test DFS collection
    let dfs_collector = DfsCollector::new();
    let dfs_paths = dfs_collector.collect_paths(&arena, 0, 3);
    assert!(!dfs_paths.is_empty());
    assert!(dfs_paths.contains(&vec![0]));
    
    // Test A* collection to specific target
    let astar_collector = AStarCollector::new(vec![4]);
    let astar_paths = astar_collector.collect_paths(&arena, 0, 5);
    assert!(!astar_paths.is_empty());
    
    // All A* paths should end at target 4
    for path in &astar_paths {
        assert_eq!(*path.last().unwrap(), 4);
        assert_eq!(path[0], 0);
    }
    
    println!("✅ Path collection algorithms test passed");
}

#[test]
fn test_edge_metadata_features() {
    let mut arena = Arena::new();
    
    let home = arena.add_node("Home");
    let work = arena.add_node("Work");
    let gym = arena.add_node("Gym");
    
    // Create edges with rich metadata
    let commute = EdgeMeta::new()
        .with_label("drive".to_string())
        .with_weight(25.0)
        .with_attr("traffic", "heavy")
        .with_attr("cost", "high");
    
    let workout = EdgeMeta::new()
        .with_label("walk".to_string())
        .with_weight(10.0)
        .with_attr("exercise", "yes")
        .with_attr("cost", "free");
    
    arena.add_edge(home, work, commute).unwrap();
    arena.add_edge(home, gym, workout).unwrap();
    
    // Test metadata access
    let home_node = arena.get_node(home).unwrap();
    
    // Find driving edge
    let drive_edge = home_node.find_edges(|e| {
        e.meta.label.as_deref() == Some("drive")
    }).next().unwrap();
    
    assert_eq!(drive_edge.to, work);
    assert_eq!(drive_edge.meta.weight, Some(25.0));
    assert_eq!(drive_edge.meta.attrs.get("traffic"), Some(&"heavy".to_string()));
    
    // Find walking edge
    let walk_edge = home_node.find_edges(|e| {
        e.meta.attrs.get("exercise") == Some(&"yes".to_string())
    }).next().unwrap();
    
    assert_eq!(walk_edge.to, gym);
    assert_eq!(walk_edge.meta.label.as_deref(), Some("walk"));
    
    println!("✅ Edge metadata features test passed");
}

#[test] 
fn test_path_trie_advanced_operations() {
    let mut trie = PathTrie::new();
    
    // Insert hierarchical paths (like file system)
    let paths = vec![
        (vec!["usr", "bin"], "system binaries"),
        (vec!["usr", "bin", "ls"], "list files"),
        (vec!["usr", "bin", "cat"], "show file contents"),
        (vec!["usr", "local", "bin"], "local binaries"),
        (vec!["home", "user"], "user home"),
        (vec!["home", "user", "docs"], "user documents"),
    ];
    
    for (path, desc) in &paths {
        trie.insert(path, *desc);
    }
    
    // Test prefix collection
    let usr_bin_paths = trie.collect_with_prefix(&vec!["usr", "bin"]);
    assert_eq!(usr_bin_paths.len(), 3); // bin itself + ls + cat
    
    let home_user_paths = trie.collect_with_prefix(&vec!["home", "user"]);
    assert_eq!(home_user_paths.len(), 2); // user itself + docs
    
    // Test longest prefix matching
    let query = vec!["usr", "bin", "nonexistent", "file"];
    let (prefix_len, desc) = trie.longest_prefix_match(&query).unwrap();
    assert_eq!(prefix_len, 2);
    assert_eq!(*desc, "system binaries");
    
    // Test path removal
    let removed = trie.remove(&vec!["usr", "bin", "cat"]);
    assert_eq!(removed, Some("show file contents"));
    assert!(!trie.contains(&vec!["usr", "bin", "cat"]));
    assert!(trie.contains(&vec!["usr", "bin"])); // Parent should still exist
    
    // Test iterator
    let all_paths: Vec<_> = trie.iter().collect();
    assert_eq!(all_paths.len(), 5); // Original 6 minus the removed one
    
    // Test statistics
    let stats = trie.stats();
    assert_eq!(stats.value_nodes, 5);
    assert!(stats.max_depth >= 3);
    
    println!("✅ Path trie advanced operations test passed");
}

#[test]
fn test_serialization_roundtrip() {
    let mut store = PathStore::<i32, f64, String, String>::new();
    
    // Create nodes
    let nodes: Vec<_> = (0..5).map(|i| store.add_node(i * 10)).collect();
    
    // Add edges with various metadata
    for i in 0..4 {
        let meta = EdgeMeta::new()
            .with_label(format!("edge_{}", i))
            .with_weight(i as f64 * 0.5)
            .with_attr("type", "test");
        store.add_edge(i, i + 1, meta).unwrap();
    }
    
    // Store some paths
    store.store_path_dual(&[0, 1, 2], "path_012".to_string());
    store.store_path_dual(&[1, 2, 3, 4], "path_1234".to_string());
    
    // Create snapshot and serialize
    let snapshot = PathStoreSnapshot::from_path_store(&store);
    let json = snapshot.to_json().unwrap();
    
    // Deserialize and restore
    let restored_snapshot = PathStoreSnapshot::from_json(&json).unwrap();
    let restored_store = restored_snapshot.to_path_store().unwrap();
    
    // Verify data integrity
    assert_eq!(store.arena.len(), restored_store.arena.len());
    assert_eq!(store.node_paths.len(), restored_store.node_paths.len());
    assert_eq!(store.label_paths.len(), restored_store.label_paths.len());
    
    // Verify specific data
    assert_eq!(restored_store.get_by_nodes(&[0, 1, 2]), Some(&"path_012".to_string()));
    assert_eq!(restored_store.get_by_nodes(&[1, 2, 3, 4]), Some(&"path_1234".to_string()));
    
    // Verify edge labels were preserved
    let labels_012 = restored_store.nodeid_path_to_labels(&[0, 1, 2]).unwrap();
    assert_eq!(labels_012, vec!["edge_0".to_string(), "edge_1".to_string()]);
    
    // Validate restored store
    restored_store.validate().unwrap();
    
    println!("✅ Serialization roundtrip test passed");
}

#[test]
fn test_path_store_validation() {
    let mut store = PathStore::<&str>::new();
    
    let n0 = store.add_node("A");
    let n1 = store.add_node("B");
    let n2 = store.add_node("C");
    
    // Add valid edge
    store.add_edge(n0, n1, EdgeMeta::new()).unwrap();
    
    // Store valid path
    store.store_node_path(&[n0, n1], ());
    
    // Store invalid path (no edge between n1 and n2)
    store.store_node_path(&[n1, n2], ());
    
    // Validation should catch the disconnected path
    let validation_result = store.validate();
    assert!(validation_result.is_err());
    
    // Fix by adding the missing edge
    store.add_edge(n1, n2, EdgeMeta::new()).unwrap();
    
    // Now validation should pass
    let validation_result = store.validate();
    assert!(validation_result.is_ok());
    
    println!("✅ Path store validation test passed");
}

#[test]
fn test_concurrent_path_operations() {
    use std::sync::{Arc, RwLock};
    use std::thread;
    
    // Test thread safety with Arc<RwLock<>>
    let store = Arc::new(RwLock::new(PathStore::<i32>::new()));
    
    // Create nodes in main thread
    {
        let mut store = store.write().unwrap();
        for i in 0..10 {
            store.add_node(i);
        }
        
        // Add some edges
        for i in 0..9 {
            store.add_edge(i, i + 1, EdgeMeta::new()).unwrap();
        }
    }
    
    let handles: Vec<_> = (0..4).map(|thread_id| {
        let store = Arc::clone(&store);
        thread::spawn(move || {
            let mut paths_stored = 0;
            
            // Each thread stores different paths
            for i in 0..5 {
                let start = thread_id * 2;
                let end = start + i + 1;
                if end < 10 {
                    let path: Vec<_> = (start..=end).collect();
                    
                    // Read lock for checking if path exists
                    {
                        let store = store.read().unwrap();
                        if !store.contains_node_path(&path) {
                            drop(store); // Release read lock
                            
                            // Write lock for storing path
                            let mut store = store.write().unwrap();
                            store.store_node_path(&path, ());
                            paths_stored += 1;
                        }
                    }
                }
            }
            
            paths_stored
        })
    }).collect();
    
    // Wait for all threads to complete
    let total_stored: usize = handles.into_iter()
        .map(|h| h.join().unwrap())
        .sum();
    
    // Verify final state
    let store = store.read().unwrap();
    assert!(store.node_paths.len() > 0);
    println!("✅ Concurrent operations test passed - {} paths stored", total_stored);
}

#[test] 
fn test_large_graph_performance() {
    let mut arena = Arena::new();
    
    // Create a larger graph (1000 nodes)
    let node_count = 1000;
    let nodes: Vec<_> = (0..node_count).map(|i| {
        arena.add_node(format!("Node{}", i))
    }).collect();
    
    // Create edges (each node connects to next few nodes)
    for i in 0..node_count {
        for j in 1..=3 {
            if i + j < node_count {
                arena.add_edge(i, i + j, EdgeMeta::new()).unwrap();
            }
        }
    }
    
    println!("Created large graph: {} nodes, {} edges", 
             arena.len(), 
             arena.nodes().map(|(_, n)| n.outgoing.len()).sum::<usize>());
    
    // Test path collection performance
    let start_time = std::time::Instant::now();
    let collector = BfsCollector::new().max_paths(1000);
    let paths = collector.collect_paths(&arena, 0, 5);
    let collection_time = start_time.elapsed();
    
    println!("Collected {} paths in {:?}", paths.len(), collection_time);
    assert!(!paths.is_empty());
    
    // Test trie insertion performance
    let mut trie = PathTrie::new();
    let start_time = std::time::Instant::now();
    for path in &paths {
        trie.insert(path, 42);
    }
    let insertion_time = start_time.elapsed();
    
    println!("Inserted {} paths into trie in {:?}", paths.len(), insertion_time);
    
    // Test query performance  
    let start_time = std::time::Instant::now();
    let mut found_count = 0;
    for path in &paths {
        if trie.contains(path) {
            found_count += 1;
        }
    }
    let query_time = start_time.elapsed();
    
    println!("Queried {} paths from trie in {:?} ({} found)", 
             paths.len(), query_time, found_count);
    
    assert_eq!(found_count, paths.len());
    
    println!("✅ Large graph performance test passed");
}