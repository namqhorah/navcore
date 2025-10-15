//! Command-line interface for navcore demonstration
//!
//! This binary provides a simple CLI to demonstrate navcore functionality:
//! building graphs, discovering paths, storing them in tries, and querying.

use navcore::{Arena, EdgeMeta, PathStore, BfsCollector, PathCollector};
use std::io::{self, Write};

fn main() {
    println!("🧭 NavCore CLI Demo");
    println!("==================");
    
    loop {
        println!("\nOptions:");
        println!("1. Demo basic arena operations");  
        println!("2. Demo path storage and querying");
        println!("3. Demo path collection algorithms");
        println!("4. Interactive graph builder");
        println!("5. Exit");
        
        print!("\nEnter choice (1-5): ");
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        
        match input.trim() {
            "1" => demo_basic_arena(),
            "2" => demo_path_storage(), 
            "3" => demo_path_collection(),
            "4" => interactive_builder(),
            "5" => {
                println!("Goodbye! 👋");
                break;
            }
            _ => println!("Invalid choice, please try again."),
        }
    }
}

fn demo_basic_arena() {
    println!("\n🏗️  Basic Arena Operations");
    println!("========================");
    
    let mut arena = Arena::new();
    
    // Create nodes
    let root = arena.add_node("Root");
    let child1 = arena.add_node("Child1");
    let child2 = arena.add_node("Child2");
    let grandchild = arena.add_node("Grandchild");
    
    println!("Created {} nodes", arena.len());
    
    // Add edges with metadata
    let edge1 = EdgeMeta::new()
        .with_label("primary".to_string())
        .with_weight(1.0)
        .with_attr("color", "blue");
        
    let edge2 = EdgeMeta::new()
        .with_label("secondary".to_string())  
        .with_weight(2.0)
        .with_attr("color", "red");
        
    let edge3 = EdgeMeta::new()
        .with_label("tertiary".to_string())
        .with_weight(0.5);
    
    arena.add_edge(root, child1, edge1).unwrap();
    arena.add_edge(root, child2, edge2).unwrap();
    arena.add_edge(child1, grandchild, edge3).unwrap();
    
    // Show node information
    for (id, node) in arena.nodes() {
        println!("\nNode {}: {}", id, node.data);
        for edge in &node.outgoing {
            let label = edge.meta.label.as_deref().unwrap_or("unlabeled");
            let weight = edge.meta.weight.unwrap_or(0.0);
            println!("  -> {} (label: {}, weight: {})", edge.to, label, weight);
        }
    }
    
    println!("\n✅ Arena validation: {:?}", arena.validate());
}

fn demo_path_storage() {
    println!("\n📂 Path Storage and Querying");  
    println!("============================");
    
    let mut store = PathStore::<&str, f64, String, String>::new();
    
    // Build a simple filesystem-like structure
    let root = store.add_node("/");
    let usr = store.add_node("usr"); 
    let bin = store.add_node("bin");
    let local = store.add_node("local");
    let local_bin = store.add_node("local_bin");
    
    // Connect with labeled edges
    store.add_edge(root, usr, EdgeMeta::new().with_label("usr".to_string())).unwrap();
    store.add_edge(usr, bin, EdgeMeta::new().with_label("bin".to_string())).unwrap();
    store.add_edge(usr, local, EdgeMeta::new().with_label("local".to_string())).unwrap();
    store.add_edge(local, local_bin, EdgeMeta::new().with_label("bin".to_string())).unwrap();
    
    // Store some paths with descriptions
    store.store_path_dual(&[root, usr, bin], "System binaries".to_string());
    store.store_path_dual(&[root, usr, local], "Local user files".to_string());
    store.store_path_dual(&[root, usr, local, local_bin], "Local binaries".to_string());
    
    println!("Stored {} node paths and {} label paths", 
             store.node_paths.len(), store.label_paths.len());
    
    // Query by node IDs
    println!("\nQuerying by node IDs:");
    let path = vec![root, usr, bin];
    if let Some(desc) = store.get_by_nodes(&path) {
        println!("  {:?} -> {}", path, desc);
    }
    
    // Query by labels  
    println!("\nQuerying by labels:");
    let labels = vec!["usr".to_string(), "local".to_string(), "bin".to_string()];
    if let Some(desc) = store.get_by_labels(&labels) {
        println!("  {:?} -> {}", labels, desc);
    }
    
    // Prefix queries
    println!("\nPrefix queries:");
    let prefix = vec!["usr".to_string()];
    let matches = store.paths_with_label_prefix(&prefix);
    for (path, desc) in matches {
        println!("  {:?} -> {}", path, desc);
    }
    
    // Longest prefix match
    let query = vec!["usr".to_string(), "local".to_string(), "nonexistent".to_string()];
    if let Some((len, desc)) = store.longest_label_prefix(&query) {
        println!("\nLongest prefix match for {:?}:", query);
        println!("  Matched {} components: {}", len, desc);
    }
    
    let stats = store.stats();
    println!("\n📊 Statistics:");
    println!("  Nodes: {}", stats.nodes);
    println!("  Node paths: {}", stats.node_paths);
    println!("  Label paths: {}", stats.label_paths);
}

fn demo_path_collection() {
    println!("\n🔍 Path Collection Algorithms");
    println!("=============================");
    
    let mut arena = Arena::new();
    
    // Create a small DAG
    let a = arena.add_node("A");
    let b = arena.add_node("B");  
    let c = arena.add_node("C");
    let d = arena.add_node("D");
    let e = arena.add_node("E");
    
    // A -> B -> D
    // A -> C -> D -> E  
    // B -> C
    arena.add_edge(a, b, EdgeMeta::new().with_label("a_to_b".to_string())).unwrap();
    arena.add_edge(a, c, EdgeMeta::new().with_label("a_to_c".to_string())).unwrap();
    arena.add_edge(b, c, EdgeMeta::new().with_label("b_to_c".to_string())).unwrap();
    arena.add_edge(b, d, EdgeMeta::new().with_label("b_to_d".to_string())).unwrap();
    arena.add_edge(c, d, EdgeMeta::new().with_label("c_to_d".to_string())).unwrap();
    arena.add_edge(d, e, EdgeMeta::new().with_label("d_to_e".to_string())).unwrap();
    
    println!("Created graph with {} nodes", arena.len());
    
    // BFS collection
    let bfs_collector = BfsCollector::new().max_paths(20);
    let bfs_paths = bfs_collector.collect_paths(&arena, a, 4);
    
    println!("\n🌊 BFS paths from node A (max depth 4):");
    for (i, path) in bfs_paths.iter().enumerate() {
        let path_str: Vec<String> = path.iter()
            .map(|&id| arena.get_node(id).unwrap().data.to_string())
            .collect();
        println!("  {}: {:?}", i + 1, path_str);
    }
    println!("  Found {} paths", bfs_paths.len());
    
    // DFS collection
    let dfs_collector = navcore::DfsCollector::new().max_paths(20);
    let dfs_paths = dfs_collector.collect_paths(&arena, a, 4);
    
    println!("\n🌳 DFS paths from node A (max depth 4):");
    for (i, path) in dfs_paths.iter().enumerate() {
        let path_str: Vec<String> = path.iter()
            .map(|&id| arena.get_node(id).unwrap().data.to_string())
            .collect();
        println!("  {}: {:?}", i + 1, path_str);
    }
    println!("  Found {} paths", dfs_paths.len());
    
    // A* to specific target  
    let astar_collector = navcore::AStarCollector::new(vec![e]).max_paths_per_target(5);
    let astar_paths = astar_collector.collect_paths(&arena, a, 6);
    
    println!("\n⭐ A* paths from A to E:");
    for (i, path) in astar_paths.iter().enumerate() {
        let path_str: Vec<String> = path.iter()
            .map(|&id| arena.get_node(id).unwrap().data.to_string())
            .collect();
        println!("  {}: {:?}", i + 1, path_str);
    }
    println!("  Found {} paths to target", astar_paths.len());
}

fn interactive_builder() {
    println!("\n🎯 Interactive Graph Builder");
    println!("============================");
    
    let mut store = PathStore::<String, f64, String, ()>::new();
    let mut node_names: Vec<String> = Vec::new();
    
    loop {
        println!("\nGraph has {} nodes, {} stored paths", 
                 store.arena.len(), store.node_paths.len());
        
        println!("\nCommands:");
        println!("  add <name>          - Add node");
        println!("  connect <from> <to> [label] - Add edge"); 
        println!("  path <node1> <node2> ...    - Store path");
        println!("  query <node1> <node2> ...   - Query path");
        println!("  collect <from> <depth>      - Collect paths from node");
        println!("  list                        - List nodes");
        println!("  back                        - Return to main menu");
        
        print!("\n> ");
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let parts: Vec<&str> = input.trim().split_whitespace().collect();
        
        if parts.is_empty() {
            continue;
        }
        
        match parts[0] {
            "add" if parts.len() >= 2 => {
                let name = parts[1..].join(" ");
                let id = store.add_node(name.clone());
                node_names.push(name.clone());
                println!("Added node {} with ID {}", name, id);
            }
            "connect" if parts.len() >= 3 => {
                if let (Some(from), Some(to)) = (find_node(&node_names, parts[1]), find_node(&node_names, parts[2])) {
                    let label = if parts.len() >= 4 {
                        Some(parts[3].to_string())
                    } else {
                        None
                    };
                    
                    let meta = if let Some(label) = label {
                        EdgeMeta::new().with_label(label)
                    } else {
                        EdgeMeta::new()
                    };
                    
                    match store.add_edge(from, to, meta) {
                        Ok(()) => println!("Connected {} -> {}", parts[1], parts[2]),
                        Err(e) => println!("Error: {}", e),
                    }
                } else {
                    println!("One or both nodes not found");
                }
            }
            "path" if parts.len() >= 2 => {
                let mut path = Vec::new();
                let mut valid = true;
                
                for node_name in &parts[1..] {
                    if let Some(id) = find_node(&node_names, node_name) {
                        path.push(id);
                    } else {
                        println!("Node '{}' not found", node_name);
                        valid = false;
                        break;
                    }
                }
                
                if valid && !path.is_empty() {
                    store.store_path_dual(&path, ());
                    println!("Stored path: {:?}", &parts[1..]);
                }
            }
            "query" if parts.len() >= 2 => {
                let mut path = Vec::new();
                let mut valid = true;
                
                for node_name in &parts[1..] {
                    if let Some(id) = find_node(&node_names, node_name) {
                        path.push(id);
                    } else {
                        println!("Node '{}' not found", node_name);
                        valid = false;
                        break;
                    }
                }
                
                if valid && !path.is_empty() {
                    if store.contains_node_path(&path) {
                        println!("✅ Path exists in store");
                        
                        // Try longest prefix match
                        if let Some((len, _)) = store.longest_node_prefix(&path) {
                            println!("   Longest prefix: {} components", len);
                        }
                    } else {
                        println!("❌ Path not found in store");
                        
                        // Check if partial path exists
                        if let Some((len, _)) = store.longest_node_prefix(&path) {
                            println!("   But found prefix of length: {}", len);
                        }
                    }
                }
            }
            "collect" if parts.len() >= 3 => {
                if let (Some(start), Ok(depth)) = (find_node(&node_names, parts[1]), parts[2].parse::<usize>()) {
                    let collector = BfsCollector::new().max_paths(50);
                    let paths = collector.collect_paths(&store.arena, start, depth);
                    
                    println!("Collected {} paths from {} (depth {}):", paths.len(), parts[1], depth);
                    for (i, path) in paths.iter().take(10).enumerate() {
                        let path_names: Vec<String> = path.iter()
                            .map(|&id| node_names.get(id).cloned().unwrap_or_else(|| format!("Node{}", id)))
                            .collect();
                        println!("  {}: {:?}", i + 1, path_names);
                    }
                    if paths.len() > 10 {
                        println!("  ... and {} more", paths.len() - 10);
                    }
                    
                    // Option to store all found paths  
                    print!("Store all these paths? (y/n): ");
                    io::stdout().flush().unwrap();
                    let mut response = String::new();
                    io::stdin().read_line(&mut response).unwrap();
                    
                    if response.trim().to_lowercase() == "y" {
                        for path in paths {
                            store.store_node_path(&path, ());
                        }
                        println!("Stored all paths");
                    }
                } else {
                    println!("Invalid node name or depth");
                }
            }
            "list" => {
                println!("Nodes:");
                for (id, name) in node_names.iter().enumerate() {
                    let outgoing = store.arena.neighbors(id).map(|edges| edges.len()).unwrap_or(0);
                    println!("  {} (ID {}): {} outgoing edges", name, id, outgoing);
                }
            }
            "back" => break,
            _ => println!("Unknown command or invalid arguments"),
        }
    }
}

fn find_node(node_names: &[String], name: &str) -> Option<usize> {
    node_names.iter().position(|n| n == name)
}