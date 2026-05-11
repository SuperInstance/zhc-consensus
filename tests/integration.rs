use zhc_consensus::{
    build_complete_graph, build_graph_from_edges, build_ring_graph,
    simulate_cluster, ZHCConsensusConfig,
};

fn test_config() -> ZHCConsensusConfig {
    ZHCConsensusConfig {
        max_deviation: 0.001,
        tolerance_ratio: 0.33,
        ..ZHCConsensusConfig::default()
    }
}

#[test]
fn integration_5_node_consensus() {
    let nodes = [1, 2, 3, 4, 5];
    let edges = [
        (1, 2), (1, 3), (1, 4), (1, 5),
        (2, 3), (2, 4), (2, 5),
        (3, 4), (3, 5),
        (4, 5),
    ];
    let cfg = test_config();
    let result = simulate_cluster(&nodes, &edges, &[], &cfg);
    assert!(result.in_consensus, "5 honest nodes should reach consensus");
    assert!(result.laman_rigid);
    assert!(result.violations.is_empty());
}

#[test]
fn integration_byzantine_triggers_violation() {
    let nodes = [1, 2, 3, 4, 5];
    let edges = [
        (1, 2), (1, 3), (1, 4), (1, 5),
        (2, 3), (2, 4), (2, 5),
        (3, 4), (3, 5),
        (4, 5),
    ];
    let cfg = test_config();
    let result = simulate_cluster(&nodes, &edges, &[2], &cfg);
    // The Byzantine node should cause holonomy violations in cycles involving it
    assert!(!result.violations.is_empty(), "Byzantine node should trigger violations");
    // But if violation ratio is within tolerance_ratio (0.33), it may still be in consensus
    // For K5 with 1 Byzantine out of 5, it depends on how many cycles involve node 2
}

#[test]
fn integration_laman_rigid_passes_for_valid_graph() {
    // K4 (complete graph of 4): E=6, 2V-3=5, E >= 5
    let graph = build_complete_graph(&[1, 2, 3, 4]);
    let topology = graph.topology_state();
    assert!(topology.laman_rigid, "K4 should be Laman rigid");
}

#[test]
fn integration_laman_rigid_fails_for_under_constrained() {
    // A path of 4 nodes: E=3, 2V-3=5, E < 5
    let nodes = [1, 2, 3, 4];
    let edges = [(1, 2), (2, 3), (3, 4)];
    let graph = build_graph_from_edges(&nodes, &edges);
    let topology = graph.topology_state();
    assert!(!topology.laman_rigid, "Path should not be Laman rigid");
}

#[test]
fn integration_ring_not_rigid() {
    // Ring of 6: V=6, E=6, 2V-3=9, E < 9
    let graph = build_ring_graph(&[1, 2, 3, 4, 5, 6]);
    let topology = graph.topology_state();
    assert!(!topology.laman_rigid, "Ring should not be Laman rigid");
}

#[test]
fn integration_complete_7_is_rigid() {
    // K7: V=7, E=21, 2V-3=11, E >= 11
    let graph = build_complete_graph(&[1, 2, 3, 4, 5, 6, 7]);
    assert!(graph.is_laman_rigid());
}

#[test]
fn integration_triangle_consensus() {
    // Triangle (K3): V=3, E=3, 2V-3=3, E >= 3 (barely rigid)
    let nodes = [1, 2, 3];
    let edges = [(1, 2), (2, 3), (3, 1)];
    let cfg = test_config();
    let result = simulate_cluster(&nodes, &edges, &[], &cfg);
    assert!(result.laman_rigid, "Triangle should be Laman rigid");
    // 3 nodes in a triangle has just 1 fundamental cycle
    assert_eq!(result.measurements.len(), 1);
}

#[test]
fn integration_chain_cannot_reach_consensus() {
    // Chain: V=4, E=3 → under-constrained
    let nodes = [1, 2, 3, 4];
    let edges = [(1, 2), (2, 3), (3, 4)];
    let cfg = test_config();
    let result = simulate_cluster(&nodes, &edges, &[], &cfg);
    assert!(!result.in_consensus, "Chain cannot reach consensus");
    assert!(!result.laman_rigid);
}

#[test]
fn integration_duplicate_edges_handled() {
    let mut graph = zhc_consensus::ConstraintGraph::new();
    graph.add_edge(1, 2);
    graph.add_edge(1, 2); // duplicate
    graph.add_edge(2, 3);
    assert_eq!(graph.edge_count(), 2, "Duplicates should be ignored");
}
