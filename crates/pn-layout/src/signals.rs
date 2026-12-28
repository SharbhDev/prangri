//! Owner-scoped reactive [`SignalGraph`] with strict cycle rejection.

use core::fmt;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Hard upper bound on live signals inside one [`SignalGraph`].
pub const MAX_SIGNAL_NODES: usize = 10_000;

/// Hard upper bound on incoming dependencies or outgoing dependents per signal node.
pub const MAX_SIGNAL_EDGES_PER_NODE: usize = 256;

/// Maximum propagation steps per [`SignalGraph::set`] call.
pub const MAX_PROPAGATION_STEPS: usize = 65_536;

/// Lifetime owner grouping related reactive signals for leak-free disposal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OwnerId(pub u64);

/// Unique identifier for one reactive signal node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SignalId(pub u64);

/// Fail-closed errors returned by [`SignalGraph`] operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignalError {
    /// Graph reached [`MAX_SIGNAL_NODES`].
    CapacityExceeded { max: usize },
    /// Referenced signal does not exist (or was disposed).
    UnknownSignal(SignalId),
    /// Adding the requested dependency edge would form a reactive cycle.
    CycleDetected,
}

impl fmt::Display for SignalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CapacityExceeded { max } => {
                write!(f, "signal graph capacity exceeded ({max} signals)")
            }
            Self::UnknownSignal(id) => write!(f, "unknown signal id {}", id.0),
            Self::CycleDetected => f.write_str("reactive signal dependency cycle rejected"),
        }
    }
}

impl core::error::Error for SignalError {}

#[derive(Clone, Debug)]
struct SignalNode {
    owner: OwnerId,
    value: u64,
    deps: Vec<SignalId>,
    dependents: Vec<SignalId>,
}

/// Owner-scoped DAG of reactive signals with cycle detection and deterministic invalidation.
#[derive(Clone, Debug)]
pub struct SignalGraph {
    next_id: u64,
    nodes: BTreeMap<SignalId, SignalNode>,
}

impl Default for SignalGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl SignalGraph {
    /// Creates an empty reactive signal graph.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            next_id: 1,
            nodes: BTreeMap::new(),
        }
    }

    /// Returns live signal count across all owners.
    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Reports whether zero signals are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Counts live signals belonging to `owner`.
    #[must_use]
    pub fn live_count_for_owner(&self, owner: OwnerId) -> usize {
        self.nodes.values().filter(|n| n.owner == owner).count()
    }

    /// Allocates a source signal owned by `owner`.
    pub fn create_signal(&mut self, owner: OwnerId, initial: u64) -> Result<SignalId, SignalError> {
        if self.nodes.len() >= MAX_SIGNAL_NODES {
            return Err(SignalError::CapacityExceeded {
                max: MAX_SIGNAL_NODES,
            });
        }
        let next_id = self
            .next_id
            .checked_add(1)
            .ok_or(SignalError::CapacityExceeded {
                max: MAX_SIGNAL_NODES,
            })?;
        let id = SignalId(self.next_id);
        self.next_id = next_id;
        self.nodes.insert(
            id,
            SignalNode {
                owner,
                value: initial,
                deps: Vec::new(),
                dependents: Vec::new(),
            },
        );
        Ok(id)
    }

    /// Allocates a derived signal depending on `deps`.
    pub fn create_derived(
        &mut self,
        owner: OwnerId,
        deps: &[SignalId],
    ) -> Result<SignalId, SignalError> {
        let mut unique_deps = Vec::new();
        let mut seen = BTreeSet::new();
        for &dep in deps {
            let pnode = self
                .nodes
                .get(&dep)
                .ok_or(SignalError::UnknownSignal(dep))?;
            if seen.insert(dep) {
                if unique_deps.len() >= MAX_SIGNAL_EDGES_PER_NODE
                    || pnode.dependents.len() >= MAX_SIGNAL_EDGES_PER_NODE
                {
                    return Err(SignalError::CapacityExceeded {
                        max: MAX_SIGNAL_EDGES_PER_NODE,
                    });
                }
                unique_deps.push(dep);
            }
        }
        let id = self.create_signal(owner, 0)?;
        for dep in unique_deps {
            self.add_dependency(id, dep)?;
        }
        Ok(id)
    }

    /// Links `derived -> dep`, rejecting self-loops, multi-hop cycles, and edge overflow fail-closed.
    pub fn add_dependency(&mut self, derived: SignalId, dep: SignalId) -> Result<(), SignalError> {
        let (already_linked, derived_deps_len) = match self.nodes.get(&derived) {
            Some(node) => (node.deps.contains(&dep), node.deps.len()),
            None => return Err(SignalError::UnknownSignal(derived)),
        };
        let parent_dependents_len = match self.nodes.get(&dep) {
            Some(node) => node.dependents.len(),
            None => return Err(SignalError::UnknownSignal(dep)),
        };
        if already_linked {
            return Ok(());
        }
        if derived == dep || self.has_ancestor(dep, derived) {
            return Err(SignalError::CycleDetected);
        }
        if derived_deps_len >= MAX_SIGNAL_EDGES_PER_NODE
            || parent_dependents_len >= MAX_SIGNAL_EDGES_PER_NODE
        {
            return Err(SignalError::CapacityExceeded {
                max: MAX_SIGNAL_EDGES_PER_NODE,
            });
        }
        if let Some(dnode) = self.nodes.get_mut(&derived) {
            dnode.deps.push(dep);
        }
        if let Some(pnode) = self.nodes.get_mut(&dep)
            && !pnode.dependents.contains(&derived)
        {
            pnode.dependents.push(derived);
        }
        Ok(())
    }

    /// Reads the stored value of `id` if live.
    #[must_use]
    pub fn get(&self, id: SignalId) -> Option<u64> {
        self.nodes.get(&id).map(|n| n.value)
    }

    /// Updates `id` and returns all downstream invalidated signals in bounded BFS order.
    pub fn set(&mut self, id: SignalId, value: u64) -> Result<Vec<SignalId>, SignalError> {
        let node = self
            .nodes
            .get_mut(&id)
            .ok_or(SignalError::UnknownSignal(id))?;
        if node.value == value {
            return Ok(Vec::new());
        }
        node.value = value;

        let mut invalidated = Vec::new();
        let mut enqueued = BTreeSet::new();
        let mut queue = VecDeque::new();
        for &child in &node.dependents {
            if enqueued.insert(child) {
                queue.push_back(child);
            }
        }

        let mut steps = 0usize;
        while let Some(cur) = queue.pop_front() {
            steps = steps.saturating_add(1);
            if steps > MAX_PROPAGATION_STEPS {
                return Err(SignalError::CycleDetected);
            }
            invalidated.push(cur);
            if let Some(cnode) = self.nodes.get(&cur) {
                for &next in &cnode.dependents {
                    if enqueued.insert(next) {
                        queue.push_back(next);
                    }
                }
            }
        }
        Ok(invalidated)
    }

    /// Reclaims every signal belonging to `owner` and removes all dangling edges.
    pub fn dispose_owner(&mut self, owner: OwnerId) -> usize {
        let removed: BTreeSet<SignalId> = self
            .nodes
            .iter()
            .filter_map(|(&id, n)| if n.owner == owner { Some(id) } else { None })
            .collect();
        if removed.is_empty() {
            return 0;
        }
        for &id in &removed {
            self.nodes.remove(&id);
        }
        for node in self.nodes.values_mut() {
            node.deps.retain(|d| !removed.contains(d));
            node.dependents.retain(|d| !removed.contains(d));
        }
        removed.len()
    }

    fn has_ancestor(&self, start: SignalId, target: SignalId) -> bool {
        let mut stack = vec![start];
        let mut visited = BTreeSet::new();
        visited.insert(start);
        while let Some(cur) = stack.pop() {
            if cur == target {
                return true;
            }
            if let Some(node) = self.nodes.get(&cur) {
                for &dep in &node.deps {
                    if visited.insert(dep) {
                        stack.push(dep);
                    }
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_signal_graph_starts_at_id_1_and_guards_id_exhaustion() -> Result<(), SignalError> {
        let mut graph = SignalGraph::default();
        let id = graph.create_signal(OwnerId(1), 42)?;
        assert_eq!(id, SignalId(1));

        graph.next_id = u64::MAX;
        assert_eq!(
            graph.create_signal(OwnerId(1), 99),
            Err(SignalError::CapacityExceeded {
                max: MAX_SIGNAL_NODES
            })
        );
        Ok(())
    }

    #[test]
    fn diamond_dag_with_20_stages_invalidates_without_exponential_blowup() -> Result<(), SignalError>
    {
        let mut graph = SignalGraph::new();
        let root = graph.create_signal(OwnerId(1), 0)?;
        let mut prev = vec![root];
        for _ in 0..20 {
            let left = graph.create_derived(OwnerId(1), &prev)?;
            let right = graph.create_derived(OwnerId(1), &prev)?;
            prev = vec![left, right];
        }
        let last_stage = prev[0];
        let invalidated = graph.set(root, 1)?;
        assert_eq!(invalidated.len(), 40);
        let unique: BTreeSet<SignalId> = invalidated.into_iter().collect();
        assert_eq!(unique.len(), 40);
        assert_eq!(
            graph.add_dependency(root, last_stage),
            Err(SignalError::CycleDetected)
        );
        Ok(())
    }

    #[test]
    fn dispose_owner_removes_all_edges_and_preserves_other_owners() -> Result<(), SignalError> {
        let mut graph = SignalGraph::new();
        let a = graph.create_signal(OwnerId(1), 1)?;
        let b = graph.create_derived(OwnerId(2), &[a])?;
        let c = graph.create_derived(OwnerId(1), &[b])?;
        assert_eq!(graph.dispose_owner(OwnerId(1)), 2);
        assert_eq!(graph.len(), 1);
        assert_eq!(graph.get(a), None);
        assert_eq!(graph.get(c), None);
        assert_eq!(graph.get(b), Some(0));
        assert_eq!(graph.set(b, 5)?, Vec::<SignalId>::new());
        Ok(())
    }

    #[test]
    fn signal_graph_enforces_edge_cap_atomically_without_orphaning_nodes() -> Result<(), SignalError>
    {
        let mut graph = SignalGraph::new();
        let owner = OwnerId(1);
        let root = graph.create_signal(owner, 0)?;
        let mut sources = Vec::with_capacity(MAX_SIGNAL_EDGES_PER_NODE + 1);
        for i in 0..=MAX_SIGNAL_EDGES_PER_NODE {
            sources.push(graph.create_signal(owner, i as u64)?);
        }

        // create_derived rejects > MAX_SIGNAL_EDGES_PER_NODE distinct deps without leaking a node.
        let len_before = graph.len();
        assert_eq!(
            graph.create_derived(owner, &sources),
            Err(SignalError::CapacityExceeded {
                max: MAX_SIGNAL_EDGES_PER_NODE
            })
        );
        assert_eq!(graph.len(), len_before);

        // Fill incoming deps of one derived node to capacity; duplicate remains idempotent.
        let derived = graph.create_derived(owner, &sources[..MAX_SIGNAL_EDGES_PER_NODE])?;
        assert_eq!(graph.add_dependency(derived, sources[0]), Ok(()));
        assert_eq!(
            graph.add_dependency(derived, sources[MAX_SIGNAL_EDGES_PER_NODE]),
            Err(SignalError::CapacityExceeded {
                max: MAX_SIGNAL_EDGES_PER_NODE
            })
        );
        assert_eq!(
            graph
                .nodes
                .get(&sources[MAX_SIGNAL_EDGES_PER_NODE])
                .map(|n| n.dependents.len()),
            Some(0)
        );

        // Fill outgoing dependents of root to capacity; create_derived must fail without orphan.
        for _ in 0..MAX_SIGNAL_EDGES_PER_NODE {
            let _ = graph.create_derived(owner, &[root])?;
        }
        let full_len = graph.len();
        assert_eq!(
            graph.create_derived(owner, &[root]),
            Err(SignalError::CapacityExceeded {
                max: MAX_SIGNAL_EDGES_PER_NODE
            })
        );
        assert_eq!(graph.len(), full_len);
        Ok(())
    }
}
