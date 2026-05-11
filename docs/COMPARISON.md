# ZHC vs PBFT vs Raft vs CRDTs

## Overview

| Property | ZHC | PBFT | Raft | CRDTs |
|----------|-----|------|------|-------|
| **Approach** | Geometric measurement | Voting | Leader election | Conflict-free replication |
| **Complexity** | O(C) | O(N²) | O(N) | O(N) |
| **FLP bound** | Not applicable | Subject to | Subject to | Not applicable* |
| **Byzantine** | Yes (by holonomy deviation) | Yes (3f+1) | No (crash fault only) | No |
| **Latency** | ~38ns/cycle | Round-based | Leader-based | Eventual |
| **Network** | Any topology | Fully connected | Star to leader | Mesh |
| **Trust** | Optional (Pythagorean48) | None | None | None |

\*CRDTs avoid FLP by design (conflict-free, eventual consistency) but at the cost of strong consistency guarantees.

## Detailed Comparison

### ZHC (Zero Holonomy Consensus)

**Strengths:**
- O(C) complexity — scales with graph connectivity, not node count
- Byzantine fault detection via holonomy deviation
- FLP impossibility doesn't apply (measurement, not agreement)
- No leader, no voting, no rounds
- Works on any graph topology
- Sub-microsecond detection latency

**Weaknesses:**
- Requires Laman-rigid constraint graph
- Is a detector, not an agreement protocol — needs a separate mechanism to enforce state after detection
- Requires known or measurable transformations between nodes
- New concept — less battle-tested than PBFT/Raft

### PBFT (Practical Byzantine Fault Tolerance)

**Strengths:**
- Proven in production (Hyperledger, Zilliqa)
- Handles Byzantine faults
- Rigorous formal proof

**Weaknesses:**
- O(N²) message complexity — doesn't scale past ~100 nodes
- Requires 3f+1 nodes for f Byzantine tolerance
- Multiple rounds per consensus (pre-prepare, prepare, commit)
- Subject to FLP impossibility in async networks
- Leader-based bottleneck

### Raft

**Strengths:**
- Simpler than Paxos
- Widely adopted (etcd, Consul, Kafka)
- O(N) message complexity

**Weaknesses:**
- Crash-fault only (no Byzantine tolerance)
- Leader election latency
- Subject to FLP impossibility
- Requires stable leader

### CRDTs (Conflict-free Replicated Data Types)

**Strengths:**
- No coordination needed
- Eventual consistency guaranteed
- Works in offline/disconnected environments

**Weaknesses:**
- Eventual consistency only (not strong consistency)
- Limited to commutative/associative operations
- No Byzantine fault tolerance
- State convergence can be slow

## When to Use Each

| Use Case | Recommended |
|----------|-------------|
| Byzantine-safe, strong consistency | **ZHC** (with enforcement layer) |
| Permissioned blockchain | **ZHC** (geometric verification) |
| Production Byzantine systems | **PBFT** (mature) |
| Simple crash-tolerant systems | **Raft** |
| Offline-first, collaborative editing | **CRDTs** |
| Sub-microsecond detection needed | **ZHC** |
| Large-scale IoT sensor consensus | **ZHC** (topology-aware) |

## The ZHC Advantage

The fundamental insight: **voting is a hack for measurement**. PBFT and Raft use voting because they have no direct way to observe whether nodes agree. ZHC observes agreement directly through holonomy.

This is like the difference between:
- **Voting**: asking every person in a room whether it's cold, then counting responses
- **Measurement**: just looking at the thermometer

Both tell you the temperature. One does it with O(N) messages. The other does it with one measurement.
