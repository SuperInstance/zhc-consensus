use clap::{Parser, Subcommand};
use zhc_consensus::{
    build_complete_graph, build_graph_from_edges, build_ring_graph,
    check_consensus, ZHCConsensusConfig,
};

#[derive(Parser)]
#[command(name = "zhc", version, about = "Zero Holonomy Consensus - geometric consensus without voting")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a ZHC configuration file
    Init {
        /// Number of nodes in the cluster
        #[arg(short, long, default_value_t = 5)]
        nodes: usize,
        /// Output path for the config file
        #[arg(short, long, default_value = "zhc-config.json")]
        output: String,
    },
    /// Check consensus status of a constraint graph
    Check {
        /// Comma-separated node IDs (e.g., "1,2,3,4,5")
        #[arg(short, long)]
        nodes: String,
        /// Comma-separated edges (e.g., "1-2,2-3,3-1")
        #[arg(short, long, default_value = "")]
        edges: String,
        /// Comma-separated Byzantine node IDs
        #[arg(short, long, default_value = "")]
        byzantine: String,
        /// Config file path
        #[arg(short, long, default_value = "zhc-config.json")]
        config: Option<String>,
        /// Use ring topology
        #[arg(long)]
        ring: bool,
        /// Use complete graph topology
        #[arg(long)]
        complete: bool,
    },
    /// Show constraint graph information
    Graph {
        /// Comma-separated node IDs
        #[arg(short, long)]
        nodes: String,
        /// Comma-separated edges
        #[arg(short, long)]
        edges: String,
    },
    /// Show detected violations in a constraint graph
    Violations {
        /// Comma-separated node IDs
        #[arg(short, long)]
        nodes: String,
        /// Comma-separated edges
        #[arg(short, long)]
        edges: String,
        /// Comma-separated Byzantine node IDs
        #[arg(short, long, default_value = "")]
        byzantine: String,
    },
    /// Show ZHC status summary
    Status,
}

fn parse_nodes(s: &str) -> Vec<u64> {
    s.split(',')
        .filter_map(|n| n.trim().parse::<u64>().ok())
        .collect()
}

fn parse_edges(s: &str) -> Vec<(u64, u64)> {
    s.split(',')
        .filter_map(|pair| {
            let parts: Vec<&str> = pair.trim().split('-').collect();
            if parts.len() == 2 {
                let a = parts[0].trim().parse::<u64>().ok()?;
                let b = parts[1].trim().parse::<u64>().ok()?;
                Some((a, b))
            } else {
                None
            }
        })
        .collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { nodes, output } => {
            let config = ZHCConsensusConfig::new(nodes);
            config.to_file(&output)?;
            println!("✅ Initialized ZHC config at {}", output);
            println!("   Nodes: {}", config.min_nodes);
            println!("   Max deviation: {}", config.max_deviation);
            println!("   Tolerance ratio: {}", config.tolerance_ratio);
            println!("   Check interval: {}ms", config.check_interval_ms);
        }

        Commands::Check {
            nodes,
            edges,
            byzantine,
            config,
            ring,
            complete,
        } => {
            let cfg = match &config {
                Some(path) => match ZHCConsensusConfig::from_file(path) {
                    Ok(cfg) => cfg,
                    Err(_) => {
                        eprintln!("⚠️  Config file not found, using defaults.");
                        ZHCConsensusConfig::default()
                    }
                },
                None => ZHCConsensusConfig::default(),
            };

            // Default to complete graph when no topology is specified
            let use_ring = ring;
            let use_complete = complete || (!ring && edges.is_empty());

            let node_ids = parse_nodes(&nodes);
            let byz_nodes = if byzantine.is_empty() {
                vec![]
            } else {
                parse_nodes(&byzantine)
            };

            let graph = if use_ring {
                build_ring_graph(&node_ids)
            } else if use_complete {
                build_complete_graph(&node_ids)
            } else {
                let edge_pairs = parse_edges(&edges);
                build_graph_from_edges(&node_ids, &edge_pairs)
            };

            let result = check_consensus(&graph, &byz_nodes, &cfg, 1);

            println!("🔮 Zero Holonomy Consensus Check");
            println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
            println!("In consensus:     {}", result.in_consensus);
            println!("Laman rigid:      {}", result.laman_rigid);
            println!("Vertices:         {}", result.topology.vertices);
            println!("Edges:            {}", result.topology.edges);
            println!("Components:       {}", result.topology.components);
            println!("β₁ (Betti-1):     {}", result.topology.betti_1);
            println!("Emergence:        {}", result.topology.emergence_possible);
            println!("Measurements:     {}", result.measurements.len());
            println!("Violations:       {}", result.violations.len());

            for v in &result.violations {
                println!(
                    "  ⚠️  Violation: cycle {:?} — holonomy = {:.6}",
                    v.cycle, v.holonomy
                );
            }
        }

        Commands::Graph { nodes, edges } => {
            let node_ids = parse_nodes(&nodes);
            let edge_pairs = parse_edges(&edges);
            let graph = build_graph_from_edges(&node_ids, &edge_pairs);
            let topology = graph.topology_state();
            let cycles = graph.find_fundamental_cycles();

            println!("📊 Constraint Graph");
            println!("━━━━━━━━━━━━━━━━━━");
            println!("Vertices:     {}", topology.vertices);
            println!("Edges:        {}", topology.edges);
            println!("Components:   {}", topology.components);
            println!("β₁:           {}", topology.betti_1);
            println!("Laman rigid:  {}", topology.laman_rigid);
            println!("Emergence:    {}", topology.emergence_possible);
            println!();
            println!("Fundamental cycles: {}", cycles.len());
            for (i, cycle) in cycles.iter().enumerate() {
                let cycle_str: Vec<String> = cycle.iter().map(|n| n.to_string()).collect();
                println!("  Cycle {}: [{}]", i + 1, cycle_str.join(", "));
            }
        }

        Commands::Violations {
            nodes,
            edges,
            byzantine,
        } => {
            let cfg = ZHCConsensusConfig::default();
            let node_ids = parse_nodes(&nodes);
            let edge_pairs = parse_edges(&edges);
            let byz_nodes = parse_nodes(&byzantine);
            let graph = build_graph_from_edges(&node_ids, &edge_pairs);
            let result = check_consensus(&graph, &byz_nodes, &cfg, 1);

            println!("🚨 ZHC Violations");
            println!("━━━━━━━━━━━━━━");
            println!("Total measurements: {}", result.measurements.len());
            println!("Violations:         {}", result.violations.len());

            if result.violations.is_empty() {
                println!("No violations detected — consensus achieved.");
            } else {
                for v in &result.violations {
                    println!(
                        "  ⚠️  Cycle [{:?}] — holonomy = {:.6}",
                        v.cycle, v.holonomy
                    );
                }
            }
        }

        Commands::Status => {
            println!("🔮 ZHC Status");
            println!("━━━━━━━━━━━━");
            println!("Library: zhc-consensus v{}", env!("CARGO_PKG_VERSION"));
            println!(
                "Ready:  {}",
                "yes"
            );
            println!();
            println!("Commands:");
            println!("  zhc init         — generate config file");
            println!("  zhc check        — check consensus");
            println!("  zhc graph        — show graph info");
            println!("  zhc violations   — show violations");
        }
    }

    Ok(())
}
