//! # Zero Holonomy Consensus (ZHC)
//!
//! A geometric approach to distributed consensus that replaces voting-based
//! protocols (PBFT, Raft) with measurements on the constraint graph.
//!
//! ## Core Insight
//!
//! Traditional consensus protocols use voting (O(N²) messages) to agree on
//! state. ZHC instead measures the **holonomy** of the constraint graph:
//! if the product of transformations around every fundamental cycle is
//! approximately the identity (holonomy ≈ 0), consensus is achieved.
//!
//! This avoids FLP impossibility because ZHC doesn't try to *agree* on a value —
//! it *measures* whether agreement already exists geometrically.
//!
//! ## Quick Start
//!
//! ```rust
//! use zhc_consensus::{ZHCConsensusConfig, check_consensus, build_complete_graph};
//!
//! let config = ZHCConsensusConfig::default();
//! let graph = build_complete_graph(&[1, 2, 3, 4, 5]);
//! let result = check_consensus(&graph, &[], &config, 1);
//!
//! println!("In consensus: {}", result.in_consensus);
//! println!("Laman rigid: {}", result.laman_rigid);
//! println!("Violations: {}", result.violations.len());
//! ```
//!
//! ## Modules
//!
//! - `config` — Configuration and defaults
//! - `graph` — Constraint graph, cycle detection, topology
//! - `holonomy` — Holonomy measurement and trust encoding
//! - `consensus` — Consensus checking and cluster simulation

pub mod config;
pub mod consensus;
pub mod graph;
pub mod holonomy;

pub use config::ZHCConsensusConfig;
pub use consensus::{check_consensus, simulate_cluster, ConsensusResult, now_ms};
pub use graph::{build_complete_graph, build_ring_graph, build_graph_from_edges, ConstraintGraph, TopologyState};
pub use holonomy::{measure_all_holonomy, measure_cycle_holonomy, HolonomyMeasurement, pythagorean48_trust};
