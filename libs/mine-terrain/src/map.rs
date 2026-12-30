use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::classify::{
    classify_segment, road_attributes, Layer, RightOfWay, RoadAttributes, LAYERS,
};
use crate::dem::{MineDocument, MineSegment, PitNode};
use crate::terrain::{build_terrain_mesh, TerrainMesh};

pub const SCHEMA: &str = "mine-map/1";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bounds3D {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
    pub min_z: f64,
    pub max_z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapNode {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub intersection: bool,
    pub switchback: bool,
    pub shovel_bay: bool,
    pub crusher_pocket: bool,
    pub right_of_way: RightOfWay,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapEdge {
    pub id: String,
    pub segment_id: String,
    pub layer: Layer,
    pub from: String,
    pub to: String,
    pub nodes: Vec<String>,
    pub shape: Vec<[f64; 3]>,
    pub length_m: f64,
    pub grade_pct: f64,
    pub berm_height_m: f64,
    pub name: Option<String>,
    pub road: Option<RoadAttributes>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapStats {
    pub nodes: usize,
    pub edges: usize,
    pub intersections: usize,
    pub switchbacks: usize,
    pub loading_bays: usize,
    pub dump_pockets: usize,
    pub max_grade_pct: f64,
    pub min_elevation_m: f64,
    pub max_elevation_m: f64,
    pub edges_by_layer: BTreeMap<Layer, usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MineMap {
    pub schema: String,
    pub name: String,
    pub source: String,
    pub bounds: Bounds3D,
    pub terrain: TerrainMesh,
    pub nodes: Vec<MapNode>,
    pub edges: Vec<MapEdge>,
    pub stats: MapStats,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct BuildOptions {
    pub source: String,
}

struct LayeredSegment<'a> {
    segment: &'a MineSegment,
    layers: Vec<Layer>,
    nodes: Vec<&'a PitNode>,
}

pub fn build_mine_map(doc: &MineDocument, options: &BuildOptions) -> MineMap {
    let mut warnings = Vec::new();
    let segments = resolve_segments(doc, &mut warnings);
    let split_ids = find_split_nodes(&segments);
    let bounds = compute_bounds(doc, &segments);
    let terrain = build_terrain_mesh(
        doc,
        [bounds.min_x, bounds.min_y, bounds.max_x, bounds.max_y],
    );

    let mut edges = Vec::new();
    for layered in &segments {
        let multi_layer = layered.layers.len() > 1;
        for &layer in &layered.layers {
            edges.extend(split_segment(
                layered.segment,
                layer,
                &layered.nodes,
                &split_ids,
                multi_layer,
            ));
        }
    }

    let nodes = collect_map_nodes(doc, &edges);

    let mut edges_by_layer = BTreeMap::new();
    for layer in LAYERS {
        edges_by_layer.insert(layer, 0);
    }
    let mut max_grade_pct = 0.0_f64;
    for edge in &edges {
        *edges_by_layer.entry(edge.layer).or_insert(0) += 1;
        if edge.layer.is_drivable() && edge.grade_pct.abs() > max_grade_pct {
            max_grade_pct = edge.grade_pct.abs();
        }
    }

    let intersections = nodes.iter().filter(|node| node.intersection).count();
    let switchbacks = nodes.iter().filter(|node| node.switchback).count();
    let loading_bays = nodes.iter().filter(|node| node.shovel_bay).count();
    let dump_pockets = nodes.iter().filter(|node| node.crusher_pocket).count();

    MineMap {
        schema: SCHEMA.to_string(),
        name: doc.name.clone(),
        source: options.source.clone(),
        stats: MapStats {
            nodes: nodes.len(),
            edges: edges.len(),
            intersections,
            switchbacks,
            loading_bays,
            dump_pockets,
            max_grade_pct: round2(max_grade_pct),
            min_elevation_m: bounds.min_z,
            max_elevation_m: bounds.max_z,
            edges_by_layer,
        },
        bounds,
        terrain,
        nodes,
        edges,
        warnings,
    }
}

fn resolve_segments<'a>(
    doc: &'a MineDocument,
    warnings: &mut Vec<String>,
) -> Vec<LayeredSegment<'a>> {
    let mut sorted_segments: Vec<&MineSegment> = doc.segments.iter().collect();
    sorted_segments.sort_by(|first, second| compare_ids(&first.id, &second.id));

    let mut result = Vec::new();
    for segment in sorted_segments {
        let layers = classify_segment(&segment.tags);
        if layers.is_empty() {
            continue;
        }
        let mut nodes = Vec::new();
        for node_ref in &segment.node_refs {
            match doc.nodes.get(node_ref) {
                None => warnings.push(format!(
                    "segment {} refers to missing node {}",
                    segment.id, node_ref
                )),
                Some(node) => nodes.push(node),
            }
        }
        if nodes.len() < 2 {
            warnings.push(format!(
                "segment {} has fewer than 2 known nodes and was skipped",
                segment.id
            ));
            continue;
        }
        result.push(LayeredSegment {
            segment,
            layers,
            nodes,
        });
    }
    result
}

fn find_split_nodes(segments: &[LayeredSegment<'_>]) -> HashSet<String> {
    let mut node_usage: HashMap<&str, usize> = HashMap::new();
    let mut split_ids = HashSet::new();

    for layered in segments {
        if let Some(first) = layered.nodes.first() {
            split_ids.insert(first.id.clone());
        }
        if let Some(last) = layered.nodes.last() {
            split_ids.insert(last.id.clone());
        }
        for node in &layered.nodes {
            *node_usage.entry(node.id.as_str()).or_insert(0) += 1;
            if !node.tags.is_empty() {
                split_ids.insert(node.id.clone());
            }
        }
    }

    for (node_id, count) in node_usage {
        if count > 1 {
            split_ids.insert(node_id.to_string());
        }
    }
    split_ids
}

fn split_segment(
    segment: &MineSegment,
    layer: Layer,
    nodes: &[&PitNode],
    split_ids: &HashSet<String>,
    multi_layer: bool,
) -> Vec<MapEdge> {
    let mut edges = Vec::new();
    let road = if layer.is_drivable() {
        Some(road_attributes(&segment.tags, layer))
    } else {
        None
    };
    let berm_height_m = segment
        .tags
        .get("berm_height_m")
        .and_then(|val| val.parse::<f64>().ok())
        .filter(|val| val.is_finite() && *val >= 0.0)
        .unwrap_or(match layer {
            Layer::SafetyBerm | Layer::HaulRamp | Layer::Switchback => 2.2,
            Layer::BenchRoad => 2.0,
            Layer::LoadingBay | Layer::DumpPocket => 2.5,
        });

    let mut chunk = vec![nodes[0]];
    let mut part_index = 0usize;

    for (index, &node) in nodes.iter().enumerate().skip(1) {
        chunk.push(node);
        if split_ids.contains(&node.id) || index == nodes.len() - 1 {
            let edge_id = if multi_layer {
                format!("s{}:{}:{}", segment.id, layer.as_str(), part_index)
            } else {
                format!("s{}:{}", segment.id, part_index)
            };
            let shape: Vec<[f64; 3]> = chunk
                .iter()
                .map(|pt| [round2(pt.x), round2(pt.y), round2(pt.z)])
                .collect();
            let (length_m, horizontal_m) = polyline_lengths(&chunk);
            let delta_z = chunk[chunk.len() - 1].z - chunk[0].z;
            let grade_pct = if horizontal_m > 1e-6 {
                round2((delta_z / horizontal_m) * 100.0)
            } else {
                0.0
            };

            edges.push(MapEdge {
                id: edge_id,
                segment_id: segment.id.clone(),
                layer,
                from: chunk[0].id.clone(),
                to: chunk[chunk.len() - 1].id.clone(),
                nodes: chunk.iter().map(|pt| pt.id.clone()).collect(),
                shape,
                length_m: round2(length_m),
                grade_pct,
                berm_height_m: round2(berm_height_m),
                name: segment.tags.get("name").cloned(),
                road: road.clone(),
            });

            chunk = vec![node];
            part_index += 1;
        }
    }

    edges
}

fn collect_map_nodes(doc: &MineDocument, edges: &[MapEdge]) -> Vec<MapNode> {
    let mut drivable_degree: HashMap<&str, usize> = HashMap::new();
    let mut referenced_ids: HashSet<&str> = HashSet::new();

    for edge in edges {
        referenced_ids.insert(edge.from.as_str());
        referenced_ids.insert(edge.to.as_str());
        if edge.layer.is_drivable() {
            *drivable_degree.entry(edge.from.as_str()).or_insert(0) += 1;
            *drivable_degree.entry(edge.to.as_str()).or_insert(0) += 1;
        }
    }

    let mut ids: Vec<&str> = referenced_ids.into_iter().collect();
    ids.sort_by(|first, second| compare_ids(first, second));

    ids.into_iter()
        .filter_map(|id| {
            let pit_node = doc.nodes.get(id)?;
            let degree = drivable_degree.get(id).copied().unwrap_or(0);
            let role = pit_node.tags.get("role").map(String::as_str);
            let switchback = role == Some("switchback")
                || pit_node.tags.get("switchback").map(String::as_str) == Some("yes");
            let shovel_bay = role == Some("shovel_bay")
                || pit_node.tags.get("facility").map(String::as_str) == Some("shovel_bay");
            let crusher_pocket = role == Some("crusher_pocket")
                || role == Some("waste_dump")
                || matches!(
                    pit_node.tags.get("facility").map(String::as_str),
                    Some("crusher_pocket" | "waste_dump")
                );
            let right_of_way = match pit_node.tags.get("right_of_way").map(String::as_str) {
                Some("haul_priority") => RightOfWay::HaulPriority,
                Some("yield_to_loaded") => RightOfWay::YieldToLoaded,
                Some("four_way_stop") => RightOfWay::FourWayStop,
                Some("bay_entry") => RightOfWay::BayEntry,
                _ if shovel_bay || crusher_pocket => RightOfWay::BayEntry,
                _ if degree >= 3 => RightOfWay::YieldToLoaded,
                _ => RightOfWay::HaulPriority,
            };

            Some(MapNode {
                id: pit_node.id.clone(),
                x: round2(pit_node.x),
                y: round2(pit_node.y),
                z: round2(pit_node.z),
                intersection: degree >= 3,
                switchback,
                shovel_bay,
                crusher_pocket,
                right_of_way,
            })
        })
        .collect()
}

fn compute_bounds(doc: &MineDocument, segments: &[LayeredSegment<'_>]) -> Bounds3D {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut min_z = f64::INFINITY;
    let mut max_z = f64::NEG_INFINITY;

    let mut include = |x_coord: f64, y_coord: f64, z_coord: f64| {
        if x_coord < min_x {
            min_x = x_coord;
        }
        if y_coord < min_y {
            min_y = y_coord;
        }
        if x_coord > max_x {
            max_x = x_coord;
        }
        if y_coord > max_y {
            max_y = y_coord;
        }
        if z_coord < min_z {
            min_z = z_coord;
        }
        if z_coord > max_z {
            max_z = z_coord;
        }
    };

    for point in &doc.survey_points {
        include(point.x, point.y, point.z);
    }
    for contour in &doc.contours {
        for pt in &contour.points {
            include(pt[0], pt[1], contour.elevation_m);
        }
    }
    for layered in segments {
        for node in &layered.nodes {
            include(node.x, node.y, node.z);
        }
    }

    if !min_x.is_finite() {
        return Bounds3D {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 0.0,
            max_y: 0.0,
            min_z: 0.0,
            max_z: 0.0,
        };
    }

    Bounds3D {
        min_x: round2(min_x),
        min_y: round2(min_y),
        max_x: round2(max_x),
        max_y: round2(max_y),
        min_z: round2(min_z),
        max_z: round2(max_z),
    }
}

fn polyline_lengths(nodes: &[&PitNode]) -> (f64, f64) {
    let mut total_3d = 0.0;
    let mut total_2d = 0.0;
    for pair in nodes.windows(2) {
        let dx = pair[1].x - pair[0].x;
        let dy = pair[1].y - pair[0].y;
        let dz = pair[1].z - pair[0].z;
        total_2d += (dx * dx + dy * dy).sqrt();
        total_3d += (dx * dx + dy * dy + dz * dz).sqrt();
    }
    (total_3d, total_2d)
}

fn compare_ids(first: &str, second: &str) -> Ordering {
    match (first.parse::<i64>(), second.parse::<i64>()) {
        (Ok(left), Ok(right)) => left.cmp(&right),
        _ => first.cmp(second),
    }
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}
