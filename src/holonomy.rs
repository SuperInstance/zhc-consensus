use crate::config::ZHCConsensusConfig;
use serde::{Deserialize, Serialize};

/// A measurement of holonomy around a fundamental cycle in the constraint graph.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HolonomyMeasurement {
    /// Unique node identifier.
    pub node_id: u64,
    /// Ordered node IDs forming the cycle.
    pub cycle: Vec<u64>,
    /// Measured holonomy (0.0 = perfect consensus).
    pub holonomy: f64,
    /// Whether holonomy is within the configured tolerance.
    pub consensus: bool,
    /// Pythagorean48 trust score (optional).
    pub trust_score: Option<f64>,
    /// Measurement timestamp (milliseconds since epoch).
    pub timestamp: u64,
}

/// Simulate a transformation matrix along an edge for holonomy computation.
///
/// In a real implementation, each edge would carry an actual transformation
/// (e.g., clock offset, state delta, position change). Here we simulate by
/// generating a small random rotation based on whether nodes agree or disagree.
///
/// Returns a 2x2 rotation angle in radians. Perfect consensus = 0.0 rotation.
/// Disagreement = small random rotation (typically 0.0–0.01 radians).
fn edge_holonomy(a: u64, b: u64, byzantine_nodes: &[u64], seed: u64) -> f64 {
    let byz_set: std::collections::HashSet<u64> = byzantine_nodes.iter().copied().collect();
    let a_bad = byz_set.contains(&a);
    let b_bad = byz_set.contains(&b);

    // If either node is Byzantine, introduce a non-zero rotation.
    if a_bad || b_bad {
        // Use a simple deterministic hash for reproducibility
        let hash = ((a.wrapping_mul(31) ^ b.wrapping_mul(17)).wrapping_add(seed)) as f64;
        let base: f64 = 0.005; // ~0.005 radians (~0.29°)
        let variation = (hash % 1000.0) / 100_000.0;
        base + variation
    } else {
        // Honest nodes converge → zero holonomy
        0.0
    }
}

/// Compute Pythagorean48 trust score for a node.
///
/// Pythagorean48 encodes trust as a 48-bit vector where each bit represents
/// a reliability dimension. The trust score is the fraction of active bits.
///
/// For now, returns a simple trust score based on whether the node is Byzantine.
pub fn pythagorean48_trust(node_id: u64, byzantine_nodes: &[u64]) -> f64 {
    let byz_set: std::collections::HashSet<u64> = byzantine_nodes.iter().copied().collect();
    if byz_set.contains(&node_id) {
        // Byzantine node: degraded trust (0.2–0.4 range)
        0.2 + ((node_id.wrapping_mul(7)) % 100) as f64 / 500.0
    } else {
        // Honest node: high trust (0.9–1.0 range)
        0.9 + ((node_id.wrapping_mul(13)) % 50) as f64 / 500.0
    }
}

/// Measure holonomy for a single cycle.
///
/// Holonomy is computed as the product of transformations along the cycle.
/// For a cycle [v0, v1, ..., vk-1, v0], the holonomy is:
///   holonomy = sum of edge_holonomy(vi, vi+1) mod 2π
///
/// In the zero-holonomy case (perfect consensus), the sum is exactly 0.
pub fn measure_cycle_holonomy(
    cycle: &[u64],
    byzantine_nodes: &[u64],
    config: &ZHCConsensusConfig,
    node_id: u64,
    timestamp: u64,
) -> HolonomyMeasurement {
    if cycle.len() < 3 {
        return HolonomyMeasurement {
            node_id,
            cycle: cycle.to_vec(),
            holonomy: 0.0,
            consensus: true,
            trust_score: None,
            timestamp,
        };
    }

    // Compute holonomy as sum of rotations around the cycle
    let mut total_holonomy = 0.0_f64;
    for i in 0..cycle.len() {
        let a = cycle[i];
        let b = cycle[(i + 1) % cycle.len()];
        total_holonomy += edge_holonomy(a, b, byzantine_nodes, timestamp);
    }

    // Normalize to [0, π)
    total_holonomy = total_holonomy.abs();
    if total_holonomy > std::f64::consts::PI {
        total_holonomy = 2.0 * std::f64::consts::PI - total_holonomy;
    }

    let consensus = total_holonomy <= config.max_deviation;

    let trust_score = if config.use_trust_encoding {
        Some(pythagorean48_trust(node_id, byzantine_nodes))
    } else {
        None
    };

    HolonomyMeasurement {
        node_id,
        cycle: cycle.to_vec(),
        holonomy: total_holonomy,
        consensus,
        trust_score,
        timestamp,
    }
}

/// Measure holonomy across all fundamental cycles of the constraint graph.
pub fn measure_all_holonomy(
    cycles: &[Vec<u64>],
    byzantine_nodes: &[u64],
    config: &ZHCConsensusConfig,
    node_id: u64,
    timestamp: u64,
) -> Vec<HolonomyMeasurement> {
    cycles
        .iter()
        .map(|cycle| measure_cycle_holonomy(cycle, byzantine_nodes, config, node_id, timestamp))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> ZHCConsensusConfig {
        ZHCConsensusConfig {
            max_deviation: 0.001,
            tolerance_ratio: 0.33,
            ..ZHCConsensusConfig::default()
        }
    }

    #[test]
    fn test_empty_cycle_consensus() {
        let cfg = test_config();
        let m = measure_cycle_holonomy(&[], &[], &cfg, 1, 0);
        assert!(m.consensus);
        assert_eq!(m.holonomy, 0.0);
    }

    #[test]
    fn test_triangle_cycle_consensus() {
        let cfg = test_config();
        // All honest nodes → should have near-zero holonomy
        let m = measure_cycle_holonomy(&[1, 2, 3], &[], &cfg, 1, 0);
        assert!(m.consensus, "Honest triangle should have zero holonomy");
        assert_eq!(m.holonomy, 0.0);
    }

    #[test]
    fn test_triangle_with_byzantine() {
        let cfg = test_config();
        // Node 2 is Byzantine → expect non-zero holonomy
        let m = measure_cycle_holonomy(&[1, 2, 3], &[2], &cfg, 1, 1000);
        assert!(!m.consensus, "Byzantine node should cause holonomy violation");
        assert!(m.holonomy > 0.0, "Should detect positive holonomy");
    }

    #[test]
    fn test_pythagorean48_trust() {
        let trust_honest = pythagorean48_trust(1, &[]);
        let trust_bad = pythagorean48_trust(1, &[1]);
        assert!(trust_honest > trust_bad, "Honest node should have higher trust");
        assert!(trust_honest > 0.8, "Honest trust should be high");
        assert!(trust_bad < 0.5, "Byzantine trust should be low");
    }

    #[test]
    fn test_trust_disabled() {
        let mut cfg = test_config();
        cfg.use_trust_encoding = false;
        let m = measure_cycle_holonomy(&[1, 2, 3], &[], &cfg, 1, 0);
        assert!(m.trust_score.is_none(), "Trust should be None when disabled");
    }

    #[test]
    fn test_trust_enabled() {
        let mut cfg = test_config();
        cfg.use_trust_encoding = true;
        let m = measure_cycle_holonomy(&[1, 2, 3], &[], &cfg, 1, 0);
        assert!(m.trust_score.is_some(), "Trust should be Some when enabled");
    }
}
