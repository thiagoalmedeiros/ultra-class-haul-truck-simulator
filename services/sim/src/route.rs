use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use crate::network::Network;

#[derive(Debug, Clone)]
pub struct Route {
    pub arc_indices: Vec<usize>,
    pub total_length_m: f64,
}

#[derive(Debug, Clone)]
struct QueueEntry {
    cost: f64,
    node: String,
}

impl PartialEq for QueueEntry {
    fn eq(&self, other: &Self) -> bool {
        self.cost.to_bits() == other.cost.to_bits() && self.node == other.node
    }
}

impl Eq for QueueEntry {}

impl PartialOrd for QueueEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for QueueEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .total_cmp(&self.cost)
            .then_with(|| self.node.cmp(&other.node))
    }
}

pub fn shortest_route(network: &Network, start: &str, goal: &str) -> Option<Route> {
    if start == goal {
        return Some(Route {
            arc_indices: Vec::new(),
            total_length_m: 0.0,
        });
    }

    let mut dist: HashMap<String, f64> = HashMap::new();
    let mut prev: HashMap<String, (String, usize)> = HashMap::new();
    let mut heap = BinaryHeap::new();

    dist.insert(start.to_string(), 0.0);
    heap.push(QueueEntry {
        cost: 0.0,
        node: start.to_string(),
    });

    while let Some(QueueEntry { cost, node }) = heap.pop() {
        if node == goal {
            break;
        }
        if let Some(&best) = dist.get(&node) {
            if cost > best + 1e-9 {
                continue;
            }
        }
        if let Some(arc_list) = network.outgoing.get(&node) {
            for &arc_idx in arc_list {
                let arc = &network.arcs[arc_idx];
                let next_cost = cost + arc.length_m;
                let better = dist
                    .get(&arc.to)
                    .map(|&existing| next_cost < existing - 1e-9)
                    .unwrap_or(true);
                if better {
                    dist.insert(arc.to.clone(), next_cost);
                    prev.insert(arc.to.clone(), (node.clone(), arc_idx));
                    heap.push(QueueEntry {
                        cost: next_cost,
                        node: arc.to.clone(),
                    });
                }
            }
        }
    }

    let total_length_m = *dist.get(goal)?;
    let mut arc_indices = Vec::new();
    let mut current = goal.to_string();
    while current != start {
        let (parent, arc_idx) = prev.get(&current)?.clone();
        arc_indices.push(arc_idx);
        current = parent;
    }
    arc_indices.reverse();

    Some(Route {
        arc_indices,
        total_length_m,
    })
}
