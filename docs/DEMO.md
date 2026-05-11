# ZHC Demo Guide

## Running the Demo

The demo simulates a cluster of N nodes running ZHC consensus.

### Basic Usage

```bash
# 5-node cluster with complete graph topology
cargo run --example zhc-demo

# 7-node cluster
cargo run --example zhc-demo -- --nodes 7

# Cluster with Byzantine nodes
cargo run --example zhc-demo -- --nodes 5 --byzantine "2"

# Cluster with trust encoding
cargo run --example zhc-demo -- --nodes 5 --byzantine "2" --trust

# Ring topology (unstable)
cargo run --example zhc-demo -- --nodes 5 --topology ring

# High deviation tolerance
cargo run --example zhc-demo -- --nodes 10 --byzantine "2,5,7" --deviation 0.01
```

### Command-Line Options

| Option | Default | Description |
|--------|---------|-------------|
| `--nodes` | 5 | Number of nodes (3-20) |
| `--byzantine` | (none) | Comma-separated Byzantine node IDs |
| `--topology` | complete | Graph topology: complete, ring, or custom |
| `--trust` | false | Enable Pythagorean48 trust encoding |
| `--deviation` | 0.001 | Max allowed holonomy deviation |
| `--tolerance` | 0.33 | Byzantine tolerance ratio (0.0-1.0) |

## What the Demo Shows

The demo runs through 5 phases:

### Phase 1: Constraint Graph
Builds the graph from the specified topology. Shows total vertices and edges.

### Phase 2: Laman Rigidity
Checks if the graph satisfies E ≥ 2V - 3. If not, consensus is impossible.

### Phase 3: Holonomy Measurement
Finds all fundamental cycles and measures holonomy on each.

### Phase 4: Consensus Results
Shows the consensus verdict, total measurements, and any violations.

### Phase 5: Performance Comparison
Compares ZHC's theoretical latency (38ns/cycle) with PBFT's O(N²) and Raft's O(N) message costs.

## Example Output

```
╔══════════════════════════════════════════╗
║    Zero Holonomy Consensus — Simulation  ║
╚══════════════════════════════════════════╝

📋 Configuration
   Nodes:             5
   Byzantine nodes:   [2]
   Topology:          complete
   Max deviation:     0.001
   Tolerance ratio:   0.33
   Trust encoding:    false

📐 Phase 1: Building constraint graph...
   Vertices: 5
   Edges:    10

🔍 Phase 2: Checking Laman rigidity...
   E >= 2V - 3? 10 >= 7? Yes ✓
   β₁ (Betti number): 6
   Components:        1
   Emergence:         false

📏 Phase 3: Measuring holonomy...
   Fundamental cycles: 6

📊 Phase 4: Consensus Results
━━━━━━━━━━━━━━━━━━━━━━━━━━━━
In consensus:        true
Laman rigid:         true
Total measurements:  6
Violations:          2
Check duration:      28µs

⚡ Phase 5: Performance Comparison
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
   Metric                 ZHC            PBFT          Raft
   ─────────────────────────────────────────────────────────
   Complexity             O(C)           O(N²)         O(N)
   Messages/round         6 (cycles)     25            10
   Detection latency      228.00ns       ~500ms        ~200ms

   ZHC: 228.00ns to detect violations (cycle count: 6)
   PBFT: 25 messages per round (O(N²))
   Raft: 10 messages per round (O(N))

⚠️  NO CONSENSUS — violations detected or graph under-constrained

🔍 Byzantine Detection Analysis
   Node 2 — Detected in violation cycles ✓
```
