use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use navcore::{Arena, EdgeMeta, PathTrie, PathStore, BfsCollector, PathCollector};

fn bench_arena_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("arena");
    
    for size in [100, 1000, 10000].iter() {
        group.bench_with_input(BenchmarkId::new("node_creation", size), size, |b, &size| {
            b.iter(|| {
                let mut arena = Arena::new();
                for i in 0..size {
                    arena.add_node(black_box(i));
                }
                arena
            })
        });
        
        group.bench_with_input(BenchmarkId::new("edge_creation", size), size, |b, &size| {
            let mut arena = Arena::new();
            for i in 0..size {
                arena.add_node(i);
            }
            
            b.iter(|| {
                let mut arena = arena.clone();
                for i in 0..(size - 1) {
                    arena.add_edge(i, i + 1, EdgeMeta::new()).unwrap();
                }
                arena
            })
        });
    }
    
    group.finish();
}

fn bench_path_trie_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_trie");
    
    for path_count in [100, 1000, 10000].iter() {
        // Insertion benchmark
        group.bench_with_input(BenchmarkId::new("insertion", path_count), path_count, |b, &path_count| {
            let paths: Vec<Vec<usize>> = (0..path_count)
                .map(|i| (0..5).map(|j| i * 5 + j).collect())
                .collect();
                
            b.iter(|| {
                let mut trie = PathTrie::new();
                for path in &paths {
                    trie.insert(black_box(path), black_box(42));
                }
                trie
            })
        });
        
        // Lookup benchmark
        group.bench_with_input(BenchmarkId::new("lookup", path_count), path_count, |b, &path_count| {
            let mut trie = PathTrie::new();
            let paths: Vec<Vec<usize>> = (0..path_count)
                .map(|i| (0..5).map(|j| i * 5 + j).collect())
                .collect();
                
            for path in &paths {
                trie.insert(path, 42);
            }
            
            b.iter(|| {
                let mut sum = 0;
                for path in &paths {
                    if let Some(val) = trie.get(black_box(path)) {
                        sum += val;
                    }
                }
                black_box(sum)
            })
        });
        
        // Prefix match benchmark
        group.bench_with_input(BenchmarkId::new("prefix_match", path_count), path_count, |b, &path_count| {
            let mut trie = PathTrie::new();
            let paths: Vec<Vec<usize>> = (0..path_count)
                .map(|i| (0..5).map(|j| i * 5 + j).collect())
                .collect();
                
            for path in &paths {
                trie.insert(path, 42);
            }
            
            let query_paths: Vec<Vec<usize>> = paths.iter()
                .map(|p| p.iter().take(3).copied().collect())
                .collect();
            
            b.iter(|| {
                let mut sum = 0;
                for path in &query_paths {
                    if let Some((len, val)) = trie.longest_prefix_match(black_box(path)) {
                        sum += len + val;
                    }
                }
                black_box(sum)
            })
        });
    }
    
    group.finish();
}

fn bench_path_collection(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_collection");
    
    for graph_size in [50, 100, 200].iter() {
        group.bench_with_input(BenchmarkId::new("bfs_collection", graph_size), graph_size, |b, &graph_size| {
            // Create a connected graph
            let mut arena = Arena::new();
            for i in 0..graph_size {
                arena.add_node(i);
            }
            
            // Create edges to form a tree + some cross-edges
            for i in 1..graph_size {
                arena.add_edge(i / 2, i, EdgeMeta::new()).unwrap(); // Tree structure
                if i > 2 && i % 3 == 0 {
                    arena.add_edge(i, i - 2, EdgeMeta::new()).unwrap(); // Some back edges
                }
            }
            
            let collector = BfsCollector::new().max_paths(500);
            
            b.iter(|| {
                let paths = collector.collect_paths(black_box(&arena), black_box(0), black_box(4));
                black_box(paths)
            })
        });
    }
    
    group.finish();
}

fn bench_path_store_dual_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_store");
    
    for path_count in [100, 500, 1000].iter() {
        group.bench_with_input(BenchmarkId::new("dual_store", path_count), path_count, |b, &path_count| {
            let mut store = PathStore::<i32, f64, String, i32>::new();
            
            // Create nodes
            for i in 0..*path_count {
                store.add_node(i);
            }
            
            // Create edges with labels
            for i in 0..(path_count - 1) {
                let meta = EdgeMeta::new().with_label(format!("edge_{}", i));
                store.add_edge(i, i + 1, meta).unwrap();
            }
            
            let paths: Vec<Vec<usize>> = (0..(*path_count / 10))
                .map(|i| (i..std::cmp::min(i + 5, *path_count)).collect())
                .collect();
            
            b.iter(|| {
                let mut store = store.clone();
                for (idx, path) in paths.iter().enumerate() {
                    store.store_path_dual(black_box(path), black_box(idx as i32));
                }
                store
            })
        });
    }
    
    group.finish();
}

fn bench_memory_usage(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory");
    
    group.bench_function("trie_vs_hashmap_paths", |b| {
        use std::collections::HashMap;
        
        let paths: Vec<Vec<usize>> = (0..1000)
            .map(|i| (0..5).map(|j| (i / 100) * 5 + j).collect()) // Many shared prefixes
            .collect();
        
        b.iter(|| {
            // Trie storage
            let mut trie = PathTrie::new();
            for (idx, path) in paths.iter().enumerate() {
                trie.insert(path, idx);
            }
            
            // HashMap storage (baseline)
            let mut map = HashMap::new();
            for (idx, path) in paths.iter().enumerate() {
                map.insert(path.clone(), idx);
            }
            
            black_box((trie, map))
        })
    });
    
    group.finish();
}

criterion_group!(
    benches,
    bench_arena_operations,
    bench_path_trie_operations,
    bench_path_collection,
    bench_path_store_dual_operations,
    bench_memory_usage
);
criterion_main!(benches);