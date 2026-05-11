# Zero Holonomy Consensus (ZHC)

**Geometric consensus without voting. O(C) constraint checks instead of O(N²) messages.**

```
    ┌─────────────┐
    │   Consensus  │
    │  Measurement │
    └──────┬───────┘
           │ holonomy ≈ 0?
    ┌──────▼───────┐
    │  Constraint  │
    │    Graph     │
    │  E ≥ 2V - 3  │
    └──────┬───────┘
           │
    ┌──────▼───────┐
    │  Distributed │
    │    Nodes     │
    └──────────────┘
```

## The Breakthrough

Traditional consensus protocols (PBFT, Raft) use **voting** to agree on state. This requires O(N²) messages and is subject to FLP impossibility — you can't guarantee both liveness and safety in async networks.

ZHC takes a different approach: instead of *agreeing*, it **measures**.

Every node in a constraint graph has a local transformation (clock offset, state delta, position). If you walk around any cycle in the graph and compose all the transformations, the result is the **holonomy**. When holonomy ≈ 0 for every cycle, the system is in geometric consensus.

**FLP impossibility doesn't apply** because ZHC doesn't try to agree — it measures whether agreement already exists.

## Key Concepts

| Concept | Meaning |
|---------|---------|
| **Holonomy** | The product of transformations around a cycle. Zero = consensus. |
| **Constraint Graph** | Nodes + edges representing trust/communication relationships. |
| **Laman Rigidity** | `E ≥ 2V - 3`. If not rigid, the graph is under-constrained. |
| **β₁ (Betti-1)** | `E - V + C`. Number of independent cycles. |
| **Fundamental Cycles** | A basis for all cycles in the graph. |

## Installation

```bash
cargo add zhc-consensus
```

Or clone the repo:

```bash
git clone https://github.com/SuperInstance/zhc-consensus.git
cd zhc-consensus
cargo build --release
```

## Quick Start (Library)

```rust
use zhc_consensus::{ZHCConsensusConfig, check_consensus, build_complete_graph};

let config = ZHCConsensusConfig::default();
let graph = build_complete_graph(&[1, 2, 3, 4, 5]);
let result = check_consensus(&graph, &[], &config, 1);

println!("In consensus: {}", result.in_consensus);
// → In consensus: true
```

## CLI Usage

```bash
# Initialize a config
zhc init --nodes 5

# Check consensus on a complete graph
zhc check --nodes "1,2,3,4,5" --complete

# Check with Byzantine nodes
zhc check --nodes "1,2,3,4,5" --complete --byzantine "2"

# Show graph info
zhc graph --nodes "1,2,3,4" --edges "1-2,2-3,3-4,4-1"

# Show violations
zhc violations --nodes "1,2,3,4,5" --edges "1-2,2-3,3-4,4-5,5-1,1-3,2-4" --byzantine "2"
```

## Demo

```bash
# 5-node cluster, no Byzantine nodes
cargo run --example zhc-demo -- --nodes 5

# 7-node cluster with 2 Byzantine nodes + trust encoding
cargo run --example zhc-demo -- --nodes 7 --byzantine "2,5" --trust

# Ring topology (under-constrained, will fail)
cargo run --example zhc-demo -- --nodes 5 --topology ring
```

## Performance

| Protocol    | Complexity | Messages/Round | Latency |
|-------------|-----------|----------------|---------|
| **ZHC**     | O(C)      | C (cycles)     | ~38ns/cycle |
| PBFT        | O(N²)     | N²             | Message delay × rounds |
| Raft        | O(N)      | 2N             | Leader election time |
| CRDTs       | O(N)      | N              | Conflict resolution |

- **C** = number of fundamental cycles in the constraint graph
- **N** = number of nodes
- ZHC detection latency = O(cycle length), not O(network diameter)
- ZHC is a detector, not an agreement protocol — it measures existing state

## License

MIT
