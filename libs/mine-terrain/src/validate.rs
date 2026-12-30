use std::collections::HashSet;

use crate::map::{MineMap, SCHEMA};

pub fn validate_mine_map(map: &MineMap) -> Vec<String> {
    let mut errors = Vec::new();

    if map.schema != SCHEMA {
        errors.push(format!(
            "unsupported schema '{}', expected '{SCHEMA}'",
            map.schema
        ));
    }

    if map.terrain.rows == 0 || map.terrain.cols == 0 {
        errors.push("terrain mesh must have positive rows and cols".to_string());
    }
    if map.terrain.elevations_m.len() != map.terrain.rows * map.terrain.cols {
        errors.push(format!(
            "terrain elevation count {} does not match rows*cols ({})",
            map.terrain.elevations_m.len(),
            map.terrain.rows * map.terrain.cols
        ));
    }
    if !map.terrain.cell_size_m.is_finite() || map.terrain.cell_size_m <= 0.0 {
        errors.push("terrain cell_size_m must be positive and finite".to_string());
    }

    let mut node_ids = HashSet::new();
    for node in &map.nodes {
        if !node_ids.insert(node.id.as_str()) {
            errors.push(format!("duplicate node id '{}'", node.id));
        }
        if !node.x.is_finite() || !node.y.is_finite() || !node.z.is_finite() {
            errors.push(format!("node '{}' has non-finite coordinates", node.id));
        }
    }

    let mut edge_ids = HashSet::new();
    for edge in &map.edges {
        if !edge_ids.insert(edge.id.as_str()) {
            errors.push(format!("duplicate edge id '{}'", edge.id));
        }
        if !node_ids.contains(edge.from.as_str()) {
            errors.push(format!(
                "edge '{}' references unknown from node '{}'",
                edge.id, edge.from
            ));
        }
        if !node_ids.contains(edge.to.as_str()) {
            errors.push(format!(
                "edge '{}' references unknown to node '{}'",
                edge.id, edge.to
            ));
        }
        if edge.shape.len() < 2 {
            errors.push(format!("edge '{}' has fewer than 2 shape points", edge.id));
        }
        if !edge.length_m.is_finite() || edge.length_m <= 0.0 {
            errors.push(format!(
                "edge '{}' has non-positive length {}",
                edge.id, edge.length_m
            ));
        }
        if !edge.grade_pct.is_finite() || edge.grade_pct.abs() > 25.0 {
            errors.push(format!(
                "edge '{}' has unrealistic grade {}%",
                edge.id, edge.grade_pct
            ));
        }
    }

    if map.stats.nodes != map.nodes.len() {
        errors.push("stats.nodes does not match nodes.len()".to_string());
    }
    if map.stats.edges != map.edges.len() {
        errors.push("stats.edges does not match edges.len()".to_string());
    }

    errors
}
