use petgraph::graph::{NodeIndex, UnGraph};
use petgraph::visit::EdgeRef;
use std::collections::{HashMap, HashSet, VecDeque};

/// Represents the topological state of the constraint graph.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopologyState {
    pub vertices: usize,
    pub edges: usize,
    pub components: usize,
    pub betti_1: usize,
    pub laman_rigid: bool,
    pub emergence_possible: bool,
}

use serde::{Deserialize, Serialize};

/// A constraint graph for ZHC consensus.
///
/// Nodes represent participants in the consensus protocol.
/// Edges represent known communication or trust relationships.
#[derive(Debug, Clone)]
pub struct ConstraintGraph {
    /// Underlying petgraph undirected graph.
    pub graph: UnGraph<u64, ()>,
    /// Map from node ID to NodeIndex.
    node_map: HashMap<u64, NodeIndex>,
    /// Map from NodeIndex to node ID.
    rev_map: HashMap<NodeIndex, u64>,
}

impl ConstraintGraph {
    /// Create a new empty constraint graph.
    pub fn new() -> Self {
        Self {
            graph: UnGraph::new_undirected(),
            node_map: HashMap::new(),
            rev_map: HashMap::new(),
            
        }
    }

    /// Add a node to the constraint graph.
    pub fn add_node(&mut self, node_id: u64) {
        if !self.node_map.contains_key(&node_id) {
            let idx = self.graph.add_node(node_id);
            self.node_map.insert(node_id, idx);
            self.rev_map.insert(idx, node_id);
        }
    }

    /// Remove a node and all its edges.
    pub fn remove_node(&mut self, node_id: u64) {
        if let Some(&idx) = self.node_map.get(&node_id) {
            self.graph.remove_node(idx);
            self.node_map.remove(&node_id);
            self.rev_map.remove(&idx);
        }
    }

    /// Add an undirected edge between two nodes.
    /// Nodes are created if they don't exist.
    pub fn add_edge(&mut self, a: u64, b: u64) {
        self.add_node(a);
        self.add_node(b);
        let ai = self.node_map[&a];
        let bi = self.node_map[&b];
        if !self.graph.contains_edge(ai, bi) {
            self.graph.add_edge(ai, bi, ());
        }
    }

    /// Check if two nodes are directly connected.
    pub fn has_edge(&self, a: u64, b: u64) -> bool {
        let ai = match self.node_map.get(&a) {
            Some(idx) => *idx,
            None => return false,
        };
        let bi = match self.node_map.get(&b) {
            Some(idx) => *idx,
            None => return false,
        };
        self.graph.contains_edge(ai, bi)
    }

    /// Get the number of vertices (nodes).
    pub fn vertex_count(&self) -> usize {
        self.node_map.len()
    }

    /// Get the number of edges.
    pub fn edge_count(&self) -> usize {
        self.graph.edge_count()
    }

    /// Get all node IDs.
    pub fn node_ids(&self) -> Vec<u64> {
        self.node_map.keys().copied().collect()
    }

    /// Get all edges as (src, dst) pairs.
    pub fn edge_pairs(&self) -> Vec<(u64, u64)> {
        self.graph
            .edge_references()
            .map(|e| {
                let src = self.rev_map[&e.source()];
                let dst = self.rev_map[&e.target()];
                (src, dst)
            })
            .collect()
    }

    /// Get neighbors of a node.
    pub fn neighbors(&self, node_id: u64) -> Vec<u64> {
        match self.node_map.get(&node_id) {
            Some(&idx) => self
                .graph
                .neighbors(idx)
                .map(|n| self.rev_map[&n])
                .collect(),
            None => vec![],
        }
    }

    /// Returns the total number of connected components (using BFS).
    pub fn count_components(&self) -> usize {
        let mut visited = HashSet::new();
        let mut components = 0;

        for &idx in self.node_map.values() {
            if visited.contains(&idx) {
                continue;
            }
            components += 1;
            let mut queue = VecDeque::new();
            queue.push_back(idx);
            visited.insert(idx);

            while let Some(current) = queue.pop_front() {
                for neighbor in self.graph.neighbors(current) {
                    if visited.insert(neighbor) {
                        queue.push_back(neighbor);
                    }
                }
            }
        }
        components
    }

    /// Compute the topological state: vertices, edges, components, β₁.
    pub fn topology_state(&self) -> TopologyState {
        let v = self.vertex_count();
        let e = self.edge_count();
        let c = self.count_components();
        let betti_1 = if v == 0 { 0 } else { e as usize + c as usize - v as usize };

        // Laman rigidity: E >= 2V-3
        let laman_rigid = e + 3 >= 2 * v as usize;
        // Emergence possibility: β₁ > V-2 means over-constrained
        let emergence_possible = betti_1 > v.saturating_sub(2);

        TopologyState {
            vertices: v,
            edges: e,
            components: c,
            betti_1,
            laman_rigid,
            emergence_possible,
        }
    }

    /// Check Laman rigidity: E >= 2V-3.
    /// Returns true if the graph is rigid in the Laman sense.
    pub fn is_laman_rigid(&self) -> bool {
        self.topology_state().laman_rigid
    }

    /// Index all fundamental cycles using a spanning tree approach.
    /// Returns a list of cycles, each as a vector of node IDs.
    pub fn find_fundamental_cycles(&self) -> Vec<Vec<u64>> {
        if self.node_map.is_empty() {
            return vec![];
        }

        let mut cycles = Vec::new();

        // Process each connected component separately
        let mut visited_global = HashSet::new();
        for &start_idx in self.node_map.values() {
            if visited_global.contains(&start_idx) {
                continue;
            }

            // BFS to find spanning tree for this component
            let mut spanning_tree: HashMap<NodeIndex, Option<(NodeIndex, u64, u64)>> = HashMap::new();
            let mut queue = VecDeque::new();
            spanning_tree.insert(start_idx, None);
            queue.push_back(start_idx);
            visited_global.insert(start_idx);

            while let Some(current) = queue.pop_front() {
                for neighbor in self.graph.neighbors(current) {
                    if !spanning_tree.contains_key(&neighbor) {
                        let src_id = self.rev_map[&current];
                        let dst_id = self.rev_map[&neighbor];
                        spanning_tree.insert(neighbor, Some((current, src_id, dst_id)));
                        queue.push_back(neighbor);
                        visited_global.insert(neighbor);
                    }
                }
            }

            // Find back edges (edges not in spanning tree)
            let tree_parents: HashSet<(NodeIndex, NodeIndex)> = spanning_tree
                .iter()
                .filter_map(|(child, parent)| parent.as_ref().map(|(p, _, _)| (*p, *child)))
                .collect();

            for edge in self.graph.edge_references() {
                let (a, b) = (edge.source(), edge.target());
                // Check if this edge is NOT in the spanning tree
                if tree_parents.contains(&(a, b)) || tree_parents.contains(&(b, a)) {
                    continue;
                }

                // This is a back edge — find the path from a to b in the tree
                if let Some(cycle) = self.path_in_tree(&spanning_tree, a, b) {
                    if cycle.len() >= 3 {
                        cycles.push(cycle);
                    }
                }
            }
        }

        cycles
    }

    /// Find the unique path between two nodes in the spanning tree.
    fn path_in_tree(
        &self,
        tree: &HashMap<NodeIndex, Option<(NodeIndex, u64, u64)>>,
        from: NodeIndex,
        to: NodeIndex,
    ) -> Option<Vec<u64>> {
        // Build path from `from` up to root
        let mut path_from = Vec::new();
        let mut cur = from;
        path_from.push(self.rev_map[&cur]);
        while let Some(parent) = tree.get(&cur).and_then(|p| p.as_ref()) {
            cur = parent.0;
            path_from.push(self.rev_map[&cur]);
        }

        // Build path from `to` up to root
        let mut path_to = Vec::new();
        cur = to;
        path_to.push(self.rev_map[&cur]);
        while let Some(parent) = tree.get(&cur).and_then(|p| p.as_ref()) {
            cur = parent.0;
            path_to.push(self.rev_map[&cur]);
        }

        // Find LCA
        let mut i = path_from.len() as isize - 1;
        let mut j = path_to.len() as isize - 1;
        while i >= 0 && j >= 0 && path_from[i as usize] == path_to[j as usize] {
            i -= 1;
            j -= 1;
        }

        // Construct cycle: path_from[0..=i] + LCA + path_to[j..=0] (reversed)
        // LCA is at path_from[i+1] = path_to[j+1]
        let lca_idx = (i + 1) as usize;
        let mut cycle = Vec::new();
        for k in 0..=i as usize {
            cycle.push(path_from[k]);
        }
        if lca_idx < path_from.len() {
            cycle.push(path_from[lca_idx]);
        }
        for k in (0..=j as usize).rev() {
            cycle.push(path_to[k]);
        }

        if cycle.len() >= 3 {
            Some(cycle)
        } else {
            None
        }
    }
}

impl Default for ConstraintGraph {
    fn default() -> Self {
        Self::new()
    }
}

/// Build a complete constraint graph connecting all nodes.
pub fn build_complete_graph(node_ids: &[u64]) -> ConstraintGraph {
    let mut graph = ConstraintGraph::new();
    for &id in node_ids {
        graph.add_node(id);
    }
    for i in 0..node_ids.len() {
        for j in (i + 1)..node_ids.len() {
            graph.add_edge(node_ids[i], node_ids[j]);
        }
    }
    graph
}

/// Build a ring constraint graph (each node connected to 2 neighbors).
pub fn build_ring_graph(node_ids: &[u64]) -> ConstraintGraph {
    let mut graph = ConstraintGraph::new();
    for &id in node_ids {
        graph.add_node(id);
    }
    let n = node_ids.len();
    for i in 0..n {
        graph.add_edge(node_ids[i], node_ids[(i + 1) % n]);
    }
    graph
}

/// Build a custom constraint graph from a list of edges.
pub fn build_graph_from_edges(nodes: &[u64], edges: &[(u64, u64)]) -> ConstraintGraph {
    let mut graph = ConstraintGraph::new();
    for &id in nodes {
        graph.add_node(id);
    }
    for &(a, b) in edges {
        graph.add_edge(a, b);
    }
    graph
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_graph() {
        let g = ConstraintGraph::new();
        assert_eq!(g.vertex_count(), 0);
        assert_eq!(g.edge_count(), 0);
    }

    #[test]
    fn test_add_nodes_and_edges() {
        let mut g = ConstraintGraph::new();
        g.add_edge(1, 2);
        g.add_edge(2, 3);
        g.add_edge(3, 1);
        assert_eq!(g.vertex_count(), 3);
        assert_eq!(g.edge_count(), 3);
        assert!(g.has_edge(1, 2));
        assert!(!g.has_edge(1, 4));
    }

    #[test]
    fn test_triangle_cycle_detection() {
        let mut g = ConstraintGraph::new();
        g.add_edge(1, 2);
        g.add_edge(2, 3);
        g.add_edge(3, 1);
        let cycles = g.find_fundamental_cycles();
        assert!(!cycles.is_empty(), "Triangle should have at least 1 cycle");
        let has_triangle = cycles.iter().any(|c| c.len() == 3);
        assert!(has_triangle, "One cycle should be a triangle");
    }

    #[test]
    fn test_square_cycle_detection() {
        let mut g = ConstraintGraph::new();
        g.add_edge(1, 2);
        g.add_edge(2, 3);
        g.add_edge(3, 4);
        g.add_edge(4, 1);
        let cycles = g.find_fundamental_cycles();
        // Square has E=4, V=4. E - V + 1 = 1 fundamental cycle. But in a simple
        // 4-cycle with a spanning tree (3 edges), there's 1 back edge = 1 cycle.
        assert_eq!(cycles.len(), 1, "Square should have exactly 1 fundamental cycle");
        assert!(cycles[0].len() >= 3);
    }

    #[test]
    fn test_ring_graph_cycle() {
        let g = build_ring_graph(&[1, 2, 3, 4, 5]);
        let state = g.topology_state();
        // Ring: V=5, E=5. E >= 2V-3? 5 >= 7? No.
        assert!(!state.laman_rigid, "Ring graph should not be Laman rigid");
        // β₁ = E - V + C = 5 - 5 + 1 = 1
        assert_eq!(state.betti_1, 1, "Ring graph should have β₁ = 1");
    }

    #[test]
    fn test_complete_graph_laman_rigid() {
        let node_ids = [1, 2, 3, 4, 5];
        let g = build_complete_graph(&node_ids);
        // Complete graph K5: V=5, E=10. E >= 2V-3? 10 >= 7? Yes.
        assert!(g.is_laman_rigid(), "K5 should be Laman rigid");
        let state = g.topology_state();
        // β₁ = E - V + C = 10 - 5 + 1 = 6
        assert_eq!(state.betti_1, 6, "K5 should have β₁ = 6");
    }

    #[test]
    fn test_remove_node() {
        let mut g = ConstraintGraph::new();
        g.add_edge(1, 2);
        g.add_edge(2, 3);
        g.remove_node(2);
        // Removing node 2 also removes its edges; isolated nodes 1 and 3 remain
        assert_eq!(g.vertex_count(), 2);
        assert_eq!(g.edge_count(), 0);
    }

    #[test]
    fn test_neighbors() {
        let mut g = ConstraintGraph::new();
        g.add_edge(1, 2);
        g.add_edge(1, 3);
        g.add_edge(1, 4);
        let mut nbrs = g.neighbors(1);
        nbrs.sort();
        assert_eq!(nbrs, vec![2, 3, 4]);
    }

    #[test]
    fn test_build_complete_graph() {
        let g = build_complete_graph(&[1, 2, 3, 4]);
        // K4: V=4, E=6
        assert_eq!(g.vertex_count(), 4);
        assert_eq!(g.edge_count(), 6);
    }

    #[test]
    fn test_topology_state() {
        let g = build_complete_graph(&[1, 2, 3]);
        // K3 (triangle): V=3, E=3, C=1
        // β₁ = E - V + C = 3 - 3 + 1 = 1
        // Laman: E >= 2V - 3? 3 >= 3? Yes (barely rigid)
        let state = g.topology_state();
        assert_eq!(state.vertices, 3);
        assert_eq!(state.edges, 3);
        assert_eq!(state.components, 1);
        assert_eq!(state.betti_1, 1);
        assert!(state.laman_rigid);
    }

    #[test]
    fn test_under_constrained_graph() {
        let g = build_ring_graph(&[1, 2, 3, 4, 5, 6]);
        // Ring: V=6, E=6. E >= 2V - 3? 6 >= 9? No.
        assert!(!g.is_laman_rigid(), "Ring graph should not be Laman rigid");
    }

    #[test]
    fn test_double_triangle_components() {
        // Two disconnected triangles
        let mut g = ConstraintGraph::new();
        g.add_edge(1, 2);
        g.add_edge(2, 3);
        g.add_edge(3, 1);
        g.add_edge(4, 5);
        g.add_edge(5, 6);
        g.add_edge(6, 4);
        assert_eq!(g.count_components(), 2);
        assert_eq!(g.vertex_count(), 6);
        assert!(!g.is_laman_rigid()); // Not connected
    }
}
