# NavCore 🧭

[![CI](https://github.com/example/navcore/workflows/CI/badge.svg)](https://github.com/example/navcore/actions)
[![Crates.io](https://img.shields.io/crates/v/navcore.svg)](https://crates.io/crates/navcore)
[![Documentation](https://docs.rs/navcore/badge.svg)](https://docs.rs/navcore)

A high-performance, arena-based node-aware datastructure library with trie-backed path storage for Rust.

## 🚀 Features

- **Arena-based storage**: Memory-efficient node storage using `Vec<Node<T>>` with stable `NodeId` references
- **Node awareness**: Each node stores rich metadata about its outgoing connections (weights, labels, attributes)
- **Path compression**: Efficient storage and querying of path sequences using tries with shared prefixes
- **Multiple data structures**: Support for lists, trees, and graphs with the same unified interface
- **Path collection**: Built-in BFS, DFS, and A* algorithms that discover and store paths automatically
- **Serialization**: Full serde support for persistence and data exchange
- **Type safety**: Zero-cost abstractions with compile-time guarantees

## 📋 Quick Start

Add to your `Cargo.toml`:

```toml
[dependencies]
navcore = "0.1"
```

### Basic Arena Usage

```rust
use navcore::{Arena, EdgeMeta};

// Create an arena and add nodes
let mut arena = Arena::new();
let root = arena.add_node("Root");
let child = arena.add_node("Child");

// Add edges with rich metadata
let edge_meta = EdgeMeta::new()
    .with_label("parent_of".to_string())
    .with_weight(1.0)
    .with_attr("relationship", "family");

arena.add_edge(root, child, edge_meta)?;

// Navigate the structure
if let Some(edges) = arena.neighbors(root) {
    for edge in edges {
        println!("Connection to {} with label: {:?}", 
                 edge.to, edge.meta.label);
    }
}
```

### Path Storage and Querying

```rust
use navcore::{PathStore, PathTrie};

let mut store = PathStore::<&str, f64, String, String>::new();

// Build graph structure
let london = store.add_node("London");
let paris = store.add_node("Paris");
let berlin = store.add_node("Berlin");

// Connect with labeled edges
store.add_edge(london, paris, 
    EdgeMeta::new().with_label("Eurostar".to_string()))?;
store.add_edge(paris, berlin,
    EdgeMeta::new().with_label("TGV".to_string()))?;

// Store paths with metadata
store.store_path_dual(&[london, paris, berlin], 
                     "European tour route".to_string());

// Query by node sequence
assert!(store.contains_node_path(&[london, paris]));

// Query by edge labels  
let labels = vec!["Eurostar".to_string(), "TGV".to_string()];
assert!(store.contains_label_path(&labels));

// Longest prefix matching
let (prefix_len, description) = store
    .longest_node_prefix(&[london, paris, berlin, /* nonexistent */ 999])
    .unwrap();
assert_eq!(prefix_len, 3); // Matches full valid path
```

### Path Collection Algorithms

```rust
use navcore::{BfsCollector, PathCollector};

// Collect all paths from a starting node
let collector = BfsCollector::new()
    .simple_paths_only(true)
    .max_paths(1000);

let paths = collector.collect_paths(&arena, start_node, max_depth);

// Automatically store discovered paths
collector.collect_and_store(&mut store, start_node, max_depth, |path| {
    format!("Path of length {}", path.len())
});
```

## 🏗️ Architecture

NavCore is built around three core concepts:

### 1. Node Awareness
Each node stores outgoing edges with rich metadata:
```rust
struct Node<T, W, L> {
    data: T,                      // Node payload
    outgoing: Vec<Edge<W, L>>,    // Aware of connections
    incoming: Vec<NodeId>,        // Reverse references
}

struct Edge<W, L> {
    to: NodeId,                   // Target node
    meta: EdgeMeta<W, L>,         // Rich metadata
}

struct EdgeMeta<W, L> {
    weight: Option<W>,            // For pathfinding
    label: Option<L>,             // Semantic labeling  
    attrs: HashMap<String, String>, // Arbitrary attributes
}
```

### 2. Arena Allocation
Nodes are stored in a contiguous `Vec` and referenced by stable indices:
- Memory efficient (no pointer indirection)
- Cache friendly (good locality)
- Avoids Rust ownership complexities
- Enables easy serialization

### 3. Path Tries
Sequences of components are stored in tries for efficient prefix operations:
- **Shared prefixes**: Common path prefixes are stored once
- **Fast queries**: O(path_length) lookup and prefix matching
- **Space efficient**: Deduplicates repeated path segments
- **Flexible keys**: Works with NodeIds, labels, or any `Hash + Eq` type

## 📊 Performance

NavCore is designed for high performance:

- **Arena allocation**: O(1) node creation, no fragmentation
- **Trie operations**: O(path_length) for insert/lookup/prefix_match
- **Path collection**: Optimized BFS/DFS with early termination
- **Memory efficiency**: Shared prefixes reduce storage requirements

Run benchmarks:
```bash
cargo bench
```

## 🔧 Use Cases

- **Graph algorithms**: Social networks, dependency graphs, state machines
- **File systems**: Directory trees with efficient path operations
- **Route planning**: Transportation networks with weighted edges
- **Game AI**: Navigation meshes, behavior trees, quest systems
- **Compilers**: ASTs, control flow graphs, symbol tables
- **Databases**: Index structures, query optimization, schema graphs

## 📖 Examples

See the [`examples/`](examples/) directory for comprehensive demonstrations:

```bash
# Run the main demo
cargo run --example demo

# Interactive CLI tool
cargo run --bin navcore-cli
```

## 🧪 Testing

```bash
# Run all tests
cargo test

# Run integration tests
cargo test --test integration_tests

# Run with coverage
cargo tarpaulin --all-features
```

## 📚 Documentation

- [API Documentation](https://docs.rs/navcore)
- [Architecture Guide](docs/architecture.md)
- [Performance Guide](docs/performance.md)
- [Examples](examples/)

## 🤝 Contributing

Contributions are welcome! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

### Development Setup

```bash
git clone https://github.com/example/navcore.git
cd navcore
cargo build
cargo test
```

## 📄 License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT License ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## 🙏 Acknowledgments

- Inspired by arena allocation patterns in game engines and compilers
- Trie algorithms adapted from succinct data structure research
- Path collection algorithms based on established graph theory

---

**NavCore** - Navigate your data structures with confidence! 🧭✨