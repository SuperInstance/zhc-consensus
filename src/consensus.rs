use crate::config::ZHCConsensusConfig;
use crate::graph::{ConstraintGraph, TopologyState};
use crate::holonomy::{measure_all_holonomy, HolonomyMeasurement};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

/// The result of a ZHC consensus check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsensusResult {
    /// Whether the system as a whole is in consensus.
    pub in_consensus: bool,
    /// All holonomy measurements across all cycles.
    pub measurements: Vec<HolonomyMeasurement>,
    /// Measurements that exceed max_deviation.
    pub violations: Vec<HolonomyMeasurement>,
    /// Current topology state of the constraint graph.
    pub topology: TopologyState,
    /// Whether the constraint graph meets Laman rigidity.
    pub laman_rigid: bool,
}

/// Current timestamp in milliseconds.
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// Perform a ZHC consensus check on the given constraint graph.
///
/// This is the core algorithm:
/// 1. Build the constraint graph from the topology
/// 2. Find all fundamental cycles
/// 3. Measure holonomy for each cycle
/// 4. Identify violations (cycles where holonomy exceeds max_deviation)
/// 5. Check Laman rigidity
/// 6. Return the consensus result
pub fn check_consensus(
    graph: &ConstraintGraph,
    byzantine_nodes: &[u64],
    config: &ZHCConsensusConfig,
    node_id: u64,
) -> ConsensusResult {
    let topology = graph.topology_state();
    let timestamp = now_ms();
    let cycles = graph.find_fundamental_cycles();

    let measurements = measure_all_holonomy(&cycles, byzantine_nodes, config, node_id, timestamp);

    // Violations = measurements where holonomy exceeds max_deviation
    let violations: Vec<HolonomyMeasurement> = measurements
        .iter()
        .filter(|m| !m.consensus)
        .cloned()
        .collect();

    // Check if we're in consensus:
    // 1. Graph must be Laman rigid (E >= 2V-3)
    // 2. The ratio of violated measurements must be within tolerance
    let laman_rigid = topology.laman_rigid;
    let violation_ratio = if measurements.is_empty() {
        0.0
    } else {
        violations.len() as f64 / measurements.len() as f64
    };
    let in_consensus = laman_rigid && violation_ratio <= config.tolerance_ratio;

    ConsensusResult {
        in_consensus,
        measurements,
        violations,
        topology,
        laman_rigid,
    }
}

/// Simulate a cluster of N nodes running ZHC consensus.
///
/// Returns the consensus result after checking all cycles.
pub fn simulate_cluster(
    node_ids: &[u64],
    edges: &[(u64, u64)],
    byzantine_nodes: &[u64],
    config: &ZHCConsensusConfig,
) -> ConsensusResult {
    let mut graph = ConstraintGraph::new();
    for &id in node_ids {
        graph.add_node(id);
    }
    for &(a, b) in edges {
        graph.add_edge(a, b);
    }

    check_consensus(&graph, byzantine_nodes, config, node_ids[0])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::build_complete_graph;

    fn test_config() -> ZHCConsensusConfig {
        ZHCConsensusConfig {
            max_deviation: 0.001,
            tolerance_ratio: 0.33,
            ..ZHCConsensusConfig::default()
        }
    }

    #[test]
    fn test_5_node_consensus() {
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
        assert!(result.laman_rigid, "K5 should be Laman rigid");
        assert!(result.violations.is_empty(), "No violations expected");
    }

    #[test]
    fn test_byzantine_violation_detection() {
        let nodes = [1, 2, 3, 4, 5];
        let edges = [
            (1, 2), (1, 3), (1, 4), (1, 5),
            (2, 3), (2, 4), (2, 5),
            (3, 4), (3, 5),
            (4, 5),
        ];
        let cfg = test_config();
        let result = simulate_cluster(&nodes, &edges, &[2], &cfg);
        // 1 out of 5 nodes is Byzantine (20%) — within 33% tolerance
        // but holonomy violations will be detected on cycles involving node 2
        assert!(!result.violations.is_empty(), "Byzantine node should cause violations");
        // Depending on how many cycles involve node 2, violation ratio may be within tolerance
        // For K5 (10 edges), many cycles involve node 2
    }

    #[test]
    fn test_under_constrained_graph() {
        // Ring of 5 nodes — not Laman rigid
        let nodes = [1, 2, 3, 4, 5];
        let edges = [(1, 2), (2, 3), (3, 4), (4, 5), (5, 1)];
        let cfg = test_config();
        let result = simulate_cluster(&nodes, &edges, &[], &cfg);
        assert!(!result.in_consensus, "Under-constrained graph cannot reach consensus");
        assert!(!result.laman_rigid, "Ring should not be Laman rigid");
    }

    #[test]
    fn test_laman_rigid_check_passes() {
        let graph = build_complete_graph(&[1, 2, 3, 4]);
        // K4: V=4, E=6. E >= 2V-3? 6 >= 5? Yes.
        let topology = graph.topology_state();
        assert!(topology.laman_rigid, "K4 should be Laman rigid");
    }

    #[test]
    fn test_laman_rigid_check_fails() {
        // Single edge: V=2, E=1. E >= 2V-3? 1 >= 1? Barely yes.
        // But for 3 nodes with 2 edges (path): V=3, E=2. 2 >= 3? No.
        let mut graph = ConstraintGraph::new();
        graph.add_edge(1, 2);
        graph.add_edge(2, 3);
        let topology = graph.topology_state();
        assert!(!topology.laman_rigid, "Path of 3 should not be Laman rigid");
    }
}
