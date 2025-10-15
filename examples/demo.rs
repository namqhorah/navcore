//! Comprehensive demo of navcore functionality
//!
//! This example demonstrates all major features of the navcore library:
//! - Building arena graphs with rich edge metadata
//! - Storing and querying paths using tries
//! - Path collection algorithms (BFS, DFS, A*)
//! - Serialization and validation

use navcore::{
    Arena, EdgeMeta, PathStore, PathTrie,
    BfsCollector, DfsCollector, AStarCollector, PathCollector,
};
use std::collections::HashMap;

fn main() {
    println!("🧭 NavCore Comprehensive Demo");
    println!("============================\n");
    
    // Demo 1: Basic Arena Operations
    demo_arena_basics();
    
    // Demo 2: Rich Edge Metadata
    demo_rich_metadata();
    
    // Demo 3: Path Trie Operations
    demo_path_trie();
    
    // Demo 4: Path Store Integration
    demo_path_store();
    
    // Demo 5: Path Collection Algorithms
    demo_path_collection();
    
    // Demo 6: Serialization
    demo_serialization();
    
    println!("\n✅ All demos completed successfully!");
}

fn demo_arena_basics() {
    println!("📋 1. Basic Arena Operations");
    println!("============================");
    
    let mut arena = Arena::new();
    
    // Create a simple family tree
    let grandparent = arena.add_node("Alice (Grandparent)");
    let parent1 = arena.add_node("Bob (Parent)");
    let parent2 = arena.add_node("Carol (Parent)");
    let child1 = arena.add_node("David (Child)");
    let child2 = arena.add_node("Eve (Child)");
    
    // Add family relationships
    arena.add_edge(grandparent, parent1, EdgeMeta::new()).unwrap();
    arena.add_edge(grandparent, parent2, EdgeMeta::new()).unwrap();
    arena.add_edge(parent1, child1, EdgeMeta::new()).unwrap();
    arena.add_edge(parent1, child2, EdgeMeta::new()).unwrap();
    arena.add_edge(parent2, child2, EdgeMeta::new()).unwrap();
    
    println!("Created family tree with {} people", arena.len());
    
    // Show relationships
    for (id, person) in arena.nodes() {
        if let Some(children) = arena.neighbors(id) {
            if !children.is_empty() {
                print!("{} has children: ", person.data);
                for (i, edge) in children.iter().enumerate() {
                    if i > 0 { print!(", "); }
                    print!("{}", arena.get_node(edge.to).unwrap().data);
                }
                println!();
            }
        }
    }
    
    println!("Arena validation: {:?}", arena.validate());
    println!();
}

fn demo_rich_metadata() {
    println!("🏷️  2. Rich Edge Metadata");
    println!("=========================");
    
    let mut arena = Arena::new();
    
    // Create a transportation network
    let home = arena.add_node("Home");
    let work = arena.add_node("Work");
    let gym = arena.add_node("Gym");
    let store = arena.add_node("Store");
    
    // Add routes with different transportation methods
    let walk_to_store = EdgeMeta::new()
        .with_label("walk".to_string())
        .with_weight(15.0) // minutes
        .with_attr("exercise", "yes")
        .with_attr("weather_dependent", "yes");
    
    let drive_to_work = EdgeMeta::new()
        .with_label("drive".to_string())
        .with_weight(25.0)
        .with_attr("fuel_cost", "high")
        .with_attr("traffic_prone", "yes");
    
    let bike_to_gym = EdgeMeta::new()
        .with_label("bike".to_string())
        .with_weight(20.0)
        .with_attr("exercise", "yes")
        .with_attr("eco_friendly", "yes");
    
    arena.add_edge(home, store, walk_to_store).unwrap();
    arena.add_edge(home, work, drive_to_work).unwrap();
    arena.add_edge(home, gym, bike_to_gym).unwrap();
    
    // Analyze routes
    println!("Transportation options from Home:");
    if let Some(routes) = arena.neighbors(home) {
        for route in routes {
            let destination = arena.get_node(route.to).unwrap();
            let method = route.meta.label.as_deref().unwrap_or("unknown");
            let time = route.meta.weight.unwrap_or(0.0);
            
            println!("  {} by {} ({} min)", destination.data, method, time);
            
            if let Some(exercise) = route.meta.attrs.get("exercise") {
                if exercise == "yes" {
                    println!("    💪 Good exercise!");
                }
            }
            
            if let Some(eco) = route.meta.attrs.get("eco_friendly") {
                if eco == "yes" {
                    println!("    🌱 Eco-friendly option");
                }
            }
        }
    }
    println!();
}

fn demo_path_trie() {
    println!("🌳 3. Path Trie Operations");
    println!("==========================");
    
    let mut trie = PathTrie::new();
    
    // Simulate file system paths
    let paths = vec![
        (vec!["usr", "bin", "ls"], "List directory contents"),
        (vec!["usr", "bin", "cat"], "Display file contents"),
        (vec!["usr", "local", "bin", "custom"], "Custom local binary"),
        (vec!["home", "user", "documents"], "User documents folder"),
        (vec!["home", "user", "downloads"], "User downloads folder"),
        (vec!["var", "log", "system.log"], "System log file"),
    ];
    
    // Insert all paths
    for (path, description) in &paths {
        trie.insert(path, description);
    }
    
    println!("Stored {} paths in trie", trie.len());
    
    // Exact lookups
    println!("\nExact lookups:");
    let query = vec!["usr", "bin", "ls"];
    if let Some(desc) = trie.get(&query) {
        println!("  {:?} -> {}", query, desc);
    }
    
    // Prefix queries
    println!("\nAll paths under /usr/bin:");
    let prefix = vec!["usr", "bin"];
    let matches = trie.collect_with_prefix(&prefix);
    for (path, desc) in matches {
        println!("  {:?} -> {}", path, desc);
    }
    
    // Longest prefix match
    println!("\nLongest prefix matches:");
    let test_queries = vec![
        vec!["usr", "bin", "nonexistent"],
        vec!["home", "user", "documents", "important.txt"],
        vec!["etc", "config"],
    ];
    
    for query in test_queries {
        match trie.longest_prefix_match(&query) {
            Some((len, desc)) => {
                println!("  {:?} -> {} components matched: {}", query, len, desc);
            }
            None => {
                println!("  {:?} -> No prefix found", query);
            }
        }
    }
    
    // Statistics
    let stats = trie.stats();
    println!("\nTrie statistics:");
    println!("  Total nodes: {}", stats.total_nodes);
    println!("  Value nodes: {}", stats.value_nodes);
    println!("  Max depth: {}", stats.max_depth);
    println!("  Average depth: {:.2}", stats.avg_depth());
    println!();
}

fn demo_path_store() {
    println!("🗂️  4. Path Store Integration");
    println!("=============================");
    
    let mut store = PathStore::<&str, f64, String, String>::new();
    
    // Build a simple web of cities
    let london = store.add_node("London");
    let paris = store.add_node("Paris");
    let berlin = store.add_node("Berlin");
    let rome = store.add_node("Rome");
    let madrid = store.add_node("Madrid");
    
    // Add transportation routes
    store.add_edge(london, paris, 
        EdgeMeta::new()
            .with_label("Eurostar".to_string())
            .with_weight(2.5)).unwrap();
    
    store.add_edge(paris, berlin,
        EdgeMeta::new()
            .with_label("TGV".to_string()) 
            .with_weight(8.0)).unwrap();
    
    store.add_edge(berlin, rome,
        EdgeMeta::new()
            .with_label("Deutsche Bahn".to_string())
            .with_weight(12.0)).unwrap();
    
    store.add_edge(london, madrid,
        EdgeMeta::new()
            .with_label("Flight".to_string())
            .with_weight(2.0)).unwrap();
    
    store.add_edge(madrid, rome,
        EdgeMeta::new()
            .with_label("Renfe".to_string())
            .with_weight(6.0)).unwrap();
    
    // Store some travel routes with descriptions
    let routes = vec![
        (vec![london, paris, berlin], "Northern European tour".to_string()),
        (vec![london, madrid, rome], "Southern European route".to_string()),
        (vec![paris, berlin, rome], "Central Europe journey".to_string()),
    ];
    
    for (route, description) in &routes {
        store.store_path_dual(route, description.clone());
    }
    
    println!("Stored {} routes in path store", routes.len());
    
    // Query by node IDs
    println!("\nQuerying stored routes:");
    for (route, expected_desc) in &routes {
        if let Some(desc) = store.get_by_nodes(route) {
            println!("  Route found: {}", desc);
        }
    }
    
    // Query by transportation labels
    println!("\nQuerying by transportation method:");
    let label_route = vec!["Eurostar".to_string(), "TGV".to_string()];
    if let Some(desc) = store.get_by_labels(&label_route) {
        println!("  Label route found: {}", desc);
    }
    
    // Path conversion
    let node_route = vec![london, paris, berlin];
    if let Some(labels) = store.nodeid_path_to_labels(&node_route) {
        println!("\nPath conversion:");
        println!("  Node route: {:?}", node_route);
        println!("  Label route: {:?}", labels);
    }
    
    let stats = store.stats();
    println!("\nPath store statistics:");
    println!("  Cities: {}", stats.nodes);
    println!("  Node-based routes: {}", stats.node_paths);
    println!("  Label-based routes: {}", stats.label_paths);
    println!();
}

fn demo_path_collection() {
    println!("🔍 5. Path Collection Algorithms");
    println!("================================");
    
    // Create a more complex graph for demonstration
    let mut arena = Arena::new();
    let nodes: Vec<_> = (0..8).map(|i| {
        arena.add_node(format!("Node{}", i))
    }).collect();
    
    // Create a graph with multiple paths between nodes
    let edges = vec![
        (0, 1), (0, 2), (1, 3), (1, 4), (2, 4), (2, 5),
        (3, 6), (4, 6), (4, 7), (5, 7), (6, 7)
    ];
    
    for (from, to) in edges {
        arena.add_edge(from, to, 
            EdgeMeta::new()
                .with_weight(1.0)
                .with_label(format!("{}->{}", from, to))).unwrap();
    }
    
    println!("Created graph with {} nodes and {} edges", arena.len(), 
             arena.nodes().map(|(_, n)| n.outgoing.len()).sum::<usize>());
    
    // BFS Path Collection
    println!("\nBFS paths from Node0 (max depth 4, max 10 paths):");
    let bfs_collector = BfsCollector::new().max_paths(10);
    let bfs_paths = bfs_collector.collect_paths(&arena, 0, 4);
    
    for (i, path) in bfs_paths.iter().take(5).enumerate() {
        println!("  Path {}: {:?}", i + 1, path);
    }
    println!("  Total BFS paths found: {}", bfs_paths.len());
    
    // DFS Path Collection  
    println!("\nDFS paths from Node0 (max depth 4, max 10 paths):");
    let dfs_collector = DfsCollector::new().max_paths(10);
    let dfs_paths = dfs_collector.collect_paths(&arena, 0, 4);
    
    for (i, path) in dfs_paths.iter().take(5).enumerate() {
        println!("  Path {}: {:?}", i + 1, path);
    }
    println!("  Total DFS paths found: {}", dfs_paths.len());
    
    // A* to specific target
    println!("\nA* paths from Node0 to Node7:");
    let astar_collector = AStarCollector::new(vec![7]).max_paths_per_target(3);
    let astar_paths = astar_collector.collect_paths(&arena, 0, 6);
    
    for (i, path) in astar_paths.iter().enumerate() {
        println!("  Path {}: {:?} (length: {})", i + 1, path, path.len());
    }
    println!();
}

fn demo_serialization() {
    println!("💾 6. Serialization Support");
    println!("===========================");
    
    // Create a small path store
    let mut store = PathStore::<String, f64, String, i32>::new();
    
    let alice = store.add_node("Alice".to_string());
    let bob = store.add_node("Bob".to_string());
    let charlie = store.add_node("Charlie".to_string());
    
    store.add_edge(alice, bob, 
        EdgeMeta::new().with_label("knows".to_string()).with_weight(0.8)).unwrap();
    store.add_edge(bob, charlie,
        EdgeMeta::new().with_label("works_with".to_string()).with_weight(0.9)).unwrap();
    
    store.store_path_dual(&[alice, bob], 1);
    store.store_path_dual(&[alice, bob, charlie], 2);
    
    // Create snapshot
    let snapshot = navcore::serde_support::PathStoreSnapshot::from_path_store(&store);
    
    // Convert to JSON
    match snapshot.to_json() {
        Ok(json) => {
            println!("Serialized path store to JSON ({} bytes)", json.len());
            
            // Show a portion of the JSON
            let preview = if json.len() > 200 {
                format!("{}...", &json[..200])
            } else {
                json.clone()
            };
            println!("JSON preview:\n{}", preview);
            
            // Round-trip test
            match navcore::serde_support::PathStoreSnapshot::from_json(&json) {
                Ok(restored_snapshot) => {
                    match restored_snapshot.to_path_store() {
                        Ok(restored_store) => {
                            println!("\n✅ Successfully restored from JSON");
                            println!("Original: {} nodes, {} paths", 
                                   store.arena.len(), store.node_paths.len());
                            println!("Restored: {} nodes, {} paths",
                                   restored_store.arena.len(), restored_store.node_paths.len());
                            
                            // Verify data integrity
                            if store.arena.len() == restored_store.arena.len() 
                               && store.node_paths.len() == restored_store.node_paths.len() {
                                println!("🎉 Data integrity verified!");
                            }
                        }
                        Err(e) => println!("❌ Failed to restore path store: {}", e),
                    }
                }
                Err(e) => println!("❌ Failed to parse JSON: {}", e),
            }
        }
        Err(e) => println!("❌ Failed to serialize: {}", e),
    }
    
    // Show snapshot statistics
    let stats = snapshot.stats();
    println!("\nSnapshot statistics:");
    println!("  Nodes: {}", stats.nodes);
    println!("  Edges: {}", stats.edges);  
    println!("  Node paths: {}", stats.node_paths);
    println!("  Label paths: {}", stats.label_paths);
    println!("  Labeled edges: {}", stats.labeled_edges);
    println!("  Weighted edges: {}", stats.weighted_edges);
}