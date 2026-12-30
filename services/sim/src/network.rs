use std::collections::BTreeMap;

use crate::map::{Layer, MineMap};

#[derive(Debug, Clone)]
pub struct DirectedArc {
    pub id: String,
    pub edge_id: String,
    pub layer: Layer,
    pub from: String,
    pub to: String,
    pub length_m: f64,
    pub grade_pct: f64,
    pub speed_limit_mps: f64,
    pub shape: Vec<[f64; 3]>,
}

#[derive(Debug, Clone)]
pub struct Network {
    pub arcs: Vec<DirectedArc>,
    pub outgoing: BTreeMap<String, Vec<usize>>,
    pub drivable_nodes: Vec<String>,
    pub shovel_bays: Vec<String>,
    pub crusher_pockets: Vec<String>,
}

pub fn build_network(map: &MineMap) -> Network {
    let mut arcs = Vec::new();
    let mut outgoing: BTreeMap<String, Vec<usize>> = BTreeMap::new();

    for edge in &map.edges {
        if !edge.layer.is_drivable() {
            continue;
        }
        let speed_limit_mps = edge
            .road
            .as_ref()
            .map(|attrs| (attrs.speed_limit_kmh / 3.6).max(3.0))
            .unwrap_or(10.0);

        let forward_idx = arcs.len();
        arcs.push(DirectedArc {
            id: format!("{}:fwd", edge.id),
            edge_id: edge.id.clone(),
            layer: edge.layer,
            from: edge.from.clone(),
            to: edge.to.clone(),
            length_m: edge.length_m.max(1.0),
            grade_pct: edge.grade_pct,
            speed_limit_mps,
            shape: edge.shape.clone(),
        });
        outgoing
            .entry(edge.from.clone())
            .or_default()
            .push(forward_idx);

        let mut reverse_shape = edge.shape.clone();
        reverse_shape.reverse();
        let reverse_idx = arcs.len();
        arcs.push(DirectedArc {
            id: format!("{}:rev", edge.id),
            edge_id: edge.id.clone(),
            layer: edge.layer,
            from: edge.to.clone(),
            to: edge.from.clone(),
            length_m: edge.length_m.max(1.0),
            grade_pct: -edge.grade_pct,
            speed_limit_mps,
            shape: reverse_shape,
        });
        outgoing
            .entry(edge.to.clone())
            .or_default()
            .push(reverse_idx);
    }

    let drivable_nodes: Vec<String> = outgoing.keys().cloned().collect();
    let shovel_bays: Vec<String> = map
        .nodes
        .iter()
        .filter(|node| node.shovel_bay && outgoing.contains_key(&node.id))
        .map(|node| node.id.clone())
        .collect();
    let crusher_pockets: Vec<String> = map
        .nodes
        .iter()
        .filter(|node| node.crusher_pocket && outgoing.contains_key(&node.id))
        .map(|node| node.id.clone())
        .collect();

    Network {
        arcs,
        outgoing,
        drivable_nodes,
        shovel_bays,
        crusher_pockets,
    }
}

pub fn interpolate_3d(shape: &[[f64; 3]], fraction: f64) -> [f64; 3] {
    if shape.is_empty() {
        return [0.0, 0.0, 0.0];
    }
    if shape.len() == 1 || fraction <= 0.0 {
        return shape[0];
    }
    if fraction >= 1.0 {
        return shape[shape.len() - 1];
    }

    let mut seg_lengths = Vec::with_capacity(shape.len() - 1);
    let mut total = 0.0;
    for pair in shape.windows(2) {
        let dx = pair[1][0] - pair[0][0];
        let dy = pair[1][1] - pair[0][1];
        let dz = pair[1][2] - pair[0][2];
        let len = (dx * dx + dy * dy + dz * dz).sqrt();
        seg_lengths.push(len);
        total += len;
    }
    if total <= 1e-6 {
        return shape[0];
    }

    let mut target = fraction * total;
    for (index, &len) in seg_lengths.iter().enumerate() {
        if target <= len || index == seg_lengths.len() - 1 {
            let local_t = if len > 1e-6 {
                (target / len).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let start = shape[index];
            let end = shape[index + 1];
            return [
                start[0] + (end[0] - start[0]) * local_t,
                start[1] + (end[1] - start[1]) * local_t,
                start[2] + (end[2] - start[2]) * local_t,
            ];
        }
        target -= len;
    }

    shape[shape.len() - 1]
}
