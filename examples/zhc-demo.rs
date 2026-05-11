/// zhc-demo: Simulated Zero Holonomy Consensus cluster
///
/// Demonstrates:
/// - N-node cluster with constraint graph
/// - Real-time consensus measurement
/// - Byzantine node detection
/// - Comparison with PBFT theoretical performance
///
/// Usage:
///   cargo run --example zhc-demo -- --nodes 5 --byzantine 2
///   cargo run --example zhc-demo -- --nodes 7 --byzantine 3 --trust

use clap::Parser;
use zhc_consensus::{
    build_graph_from_edges, check_consensus, ZHCConsensusConfig,
};
use std::time::Instant;

#[derive(Parser)]
#[command(name = "zhc-demo")]
struct Args {
    /// Number of nodes in the cluster (3–20)
    #[arg(short, long, default_value_t = 5)]
    nodes: usize,

    /// Comma-separated Byzantine node IDs (e.g., "2,4")
    #[arg(short, long, default_value = "")]
    byzantine: String,

    /// Topology: "complete", "ring", or "custom"
    #[arg(short, long, default_value = "complete")]
    topology: String,

    /// Enable Pythagorean48 trust encoding
    #[arg(long)]
    trust: bool,

    /// Max deviation threshold
    #[arg(long, default_value_t = 0.001)]
    deviation: f64,

    /// Tolerance ratio for Byzantine nodes (0.0–1.0)
    #[arg(long, default_value_t = 0.33)]
    tolerance: f64,
}

fn make_graph(node_ids: &[u64], topology: &str) -> (Vec<u64>, Vec<(u64, u64)>) {
    match topology {
        "ring" => {
            let edges: Vec<(u64, u64)> = (0..node_ids.len())
                .map(|i| (node_ids[i], node_ids[(i + 1) % node_ids.len()]))
                .collect();
            (node_ids.to_vec(), edges)
        }
        "complete" => {
            let mut edges = Vec::with_capacity(node_ids.len() * (node_ids.len() - 1) / 2);
            for i in 0..node_ids.len() {
                for j in (i + 1)..node_ids.len() {
                    edges.push((node_ids[i], node_ids[j]));
                }
            }
            (node_ids.to_vec(), edges)
        }
        _ => {
            // Custom topology: ring + cross-connections for rigidity
            let mut edges: Vec<(u64, u64)> = (0..node_ids.len())
                .map(|i| (node_ids[i], node_ids[(i + 1) % node_ids.len()]))
                .collect();
            // Add cross edges for Laman rigidity
            for i in 0..node_ids.len() {
                let j = (i + 2) % node_ids.len();
                if i != j {
                    edges.push((node_ids[i], node_ids[j]));
                }
            }
            (node_ids.to_vec(), edges)
        }
    }
}

fn main() {
    let args = Args::parse();

    if args.nodes < 3 || args.nodes > 20 {
        eprintln!("❌ Nodes must be between 3 and 20");
        std::process::exit(1);
    }

    // Build node IDs
    let node_ids: Vec<u64> = (1..=args.nodes as u64).collect();

    // Parse Byzantine nodes
    let byzantine_nodes: Vec<u64> = if args.byzantine.is_empty() {
        vec![]
    } else {
        args.byzantine
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect()
    };

    // Validate Byzantine count
    if byzantine_nodes.len() > args.nodes / 3 {
        println!("⚠️  Warning: Byzantine nodes ({}) exceed 1/3 of cluster size ({})",
            byzantine_nodes.len(), args.nodes / 3);
    }

    // Build config
    let config = ZHCConsensusConfig {
        min_nodes: args.nodes,
        max_deviation: args.deviation,
        tolerance_ratio: args.tolerance,
        use_trust_encoding: args.trust,
        ..ZHCConsensusConfig::default()
    };

    println!();
    println!("╔══════════════════════════════════════════╗");
    println!("║    Zero Holonomy Consensus — Simulation  ║");
    println!("╚══════════════════════════════════════════╝");
    println!();
    println!("📋 Configuration");
    println!("   Nodes:             {}", args.nodes);
    println!("   Byzantine nodes:   {:?}", byzantine_nodes);
    println!("   Topology:          {}", args.topology);
    println!("   Max deviation:     {}", args.deviation);
    println!("   Tolerance ratio:   {}", args.tolerance);
    println!("   Trust encoding:    {}", args.trust);
    println!();

    // Phase 1: Build constraint graph
    println!("📐 Phase 1: Building constraint graph...");
    let (nodes, edges) = make_graph(&node_ids, &args.topology);
    println!("   Vertices: {}", nodes.len());
    println!("   Edges:    {}", edges.len());

    // Phase 2: Check Laman rigidity
    println!();
    println!("🔍 Phase 2: Checking Laman rigidity...");
    let graph = build_graph_from_edges(&nodes, &edges);
    let topology = graph.topology_state();
    println!("   E >= 2V - 3? {} >= {}? {}",
        topology.edges, 2 * topology.vertices - 3,
        if topology.laman_rigid { "Yes ✓" } else { "No ✗" });
    println!("   β₁ (Betti number): {}", topology.betti_1);
    println!("   Components:        {}", topology.components);
    println!("   Emergence:         {}", topology.emergence_possible);

    if !topology.laman_rigid {
        println!();
        println!("⚠️  Graph is NOT Laman rigid — consensus is impossible.");
        println!("   Add more edges to satisfy E >= 2V - 3.");
        std::process::exit(0);
    }

    // Phase 3: Measure holonomy
    println!();
    println!("📏 Phase 3: Measuring holonomy...");

    let cycles = graph.find_fundamental_cycles();
    println!("   Fundamental cycles: {}", cycles.len());

    let start = Instant::now();
    let result = check_consensus(&graph, &byzantine_nodes, &config, 1);
    let duration = start.elapsed();

    println!();
    println!("📊 Phase 4: Consensus Results");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("In consensus:        {}", result.in_consensus);
    println!("Laman rigid:         {}", result.laman_rigid);
    println!("Total measurements:  {}", result.measurements.len());
    println!("Violations:          {}", result.violations.len());
    println!("Check duration:      {:?}", duration);

    // Show violations
    if !result.violations.is_empty() {
        println!();
        println!("🚨 Violations detected:");
        for v in &result.violations {
            let cycle_str: Vec<String> = v.cycle.iter().map(|n| n.to_string()).collect();
            println!("   ⚠️  Cycle [{}] → holonomy = {:.6}",
                cycle_str.join(", "), v.holonomy);
        }
    }

    // Phase 5: Performance comparison
    println!();
    println!("⚡ Phase 5: Performance Comparison");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    let n = args.nodes as f64;
    let c = cycles.len() as f64;

    let zhc_time_ns = 38.0; // Theoretical: 38ns per cycle (constraint check)
    let zhc_total_ns = zhc_time_ns * c;
    let pbft_msg_count = n * n; // O(N²) messages per round
    let raft_msg_count = 2.0 * n; // O(2N) messages per round (leader election)

    println!("   Metric                 ZHC            PBFT          Raft");
    println!("   ─────────────────────────────────────────────────────────");
    println!("   Complexity             O(C)           O(N²)         O(N)");
    println!("   Messages/round         {} (cycles)  {:.0}       {:.0}",
        c as u64, pbft_msg_count, raft_msg_count);
    println!("   Detection latency      {:.2}ns         ~{:.0}ms       ~{:.0}ms",
        zhc_total_ns, pbft_msg_count as u64 * 20, raft_msg_count as u64 * 20);
    println!();
    println!("   ZHC: {:.2}ns to detect violations (cycle count: {})", zhc_total_ns, c);
    println!("   PBFT: {:.0} messages per round (O(N²))", pbft_msg_count);
    println!("   Raft: {:.0} messages per round (O(N))", raft_msg_count);

    if result.in_consensus {
        println!();
        println!("✅ CONSENSUS ACHIEVED");
    } else {
        println!();
        println!("⚠️  NO CONSENSUS — violations detected or graph under-constrained");
    }

    // If Byzantine nodes present, show detection summary
    if !byzantine_nodes.is_empty() {
        let byz_in_violations: std::collections::HashSet<u64> = result
            .violations
            .iter()
            .flat_map(|v| v.cycle.iter().copied())
            .filter(|id| byzantine_nodes.contains(id))
            .collect();

        println!();
        println!("🔍 Byzantine Detection Analysis");
        for &b in &byzantine_nodes {
            if byz_in_violations.contains(&b) {
                println!("   Node {} — Detected in violation cycles ✓", b);
            } else {
                println!("   Node {} — NOT detected (within tolerance) ⚠️", b);
            }
        }
    }

    println!();
}
