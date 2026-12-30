use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::db::{Frame, SimDatabase};
use crate::map::MineMap;
use crate::modes::UnitMode;
use crate::network::{build_network, interpolate_3d, Network};
use crate::rng::Rng;
use crate::route::shortest_route;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitCounts {
    pub haul_truck: usize,
    pub light_vehicle: usize,
    pub grader: usize,
    pub water_truck: usize,
}

impl UnitCounts {
    pub fn increment(&mut self, mode: UnitMode) {
        match mode {
            UnitMode::HaulTruck => self.haul_truck += 1,
            UnitMode::LightVehicle => self.light_vehicle += 1,
            UnitMode::Grader => self.grader += 1,
            UnitMode::WaterTruck => self.water_truck += 1,
        }
    }
}

#[derive(Debug, Clone)]
pub struct UnitState {
    pub id: u32,
    pub mode: UnitMode,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub speed_mps: f64,
    pub payload_t: f64,
    pub loaded: bool,
    route_arcs: Vec<usize>,
    arc_cursor: usize,
    dist_on_arc_m: f64,
    current_node: String,
}

pub struct SimOptions<'a> {
    pub map: &'a MineMap,
    pub seed: u32,
    pub dt: f64,
    pub counts: UnitCounts,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SimSummary {
    pub tick: u64,
    pub sim_time_s: f64,
    pub units: UnitCounts,
    pub cycles: UnitCounts,
    pub frames: usize,
    pub intersections: usize,
}

pub struct Simulation {
    network: Network,
    rng: Rng,
    dt: f64,
    tick: u64,
    units: Vec<UnitState>,
    unit_counts: UnitCounts,
    cycles: UnitCounts,
    total_frames: usize,
    intersections: usize,
}

impl Simulation {
    pub fn new(options: SimOptions<'_>, db: &SimDatabase) -> Result<Self, String> {
        let network = build_network(options.map);
        if network.drivable_nodes.len() < 2 {
            return Err("mine map has fewer than 2 drivable nodes".to_string());
        }

        let mut rng = Rng::new(options.seed);
        let mut units = Vec::new();
        let mut next_id = 1u32;

        let spawn_specs = [
            (UnitMode::HaulTruck, options.counts.haul_truck),
            (UnitMode::LightVehicle, options.counts.light_vehicle),
            (UnitMode::Grader, options.counts.grader),
            (UnitMode::WaterTruck, options.counts.water_truck),
        ];

        for (mode, count) in spawn_specs {
            for index in 0..count {
                let loaded = mode == UnitMode::HaulTruck && index % 2 == 0;
                let start_node = pick_start_node(&network, mode, loaded, &mut rng);
                let goal_node = pick_goal_node(&network, mode, loaded, &start_node, &mut rng);
                let route = shortest_route(&network, &start_node, &goal_node)
                    .ok_or_else(|| format!("no route from {start_node} to {goal_node}"))?;
                let first_arc = route.arc_indices.first().copied().unwrap_or(0);
                let initial_frac = rng.next_f64() * 0.75;
                let arc = &network.arcs[first_arc];
                let pos = interpolate_3d(&arc.shape, initial_frac);
                let speed_mps =
                    mode.effective_speed_mps(arc.speed_limit_mps, arc.grade_pct, loaded);
                let payload_t = if loaded || mode == UnitMode::WaterTruck {
                    mode.nominal_payload_t()
                } else {
                    0.0
                };

                units.push(UnitState {
                    id: next_id,
                    mode,
                    x: pos[0],
                    y: pos[1],
                    z: pos[2],
                    speed_mps,
                    payload_t,
                    loaded,
                    route_arcs: route.arc_indices,
                    arc_cursor: 0,
                    dist_on_arc_m: initial_frac * arc.length_m,
                    current_node: start_node,
                });
                next_id += 1;
            }
        }

        Ok(Self {
            network,
            rng,
            dt: options.dt,
            tick: 0,
            units,
            unit_counts: options.counts,
            cycles: UnitCounts::default(),
            total_frames: 0,
            intersections: db.intersection_count(),
        })
    }

    pub fn step(&mut self, db: &mut SimDatabase) -> Result<(), String> {
        self.tick += 1;
        let mut frames = Vec::with_capacity(self.units.len());

        for unit in &mut self.units {
            if unit.route_arcs.is_empty() {
                assign_next_route(&self.network, unit, &mut self.rng);
            }
            if let Some(&arc_idx) = unit.route_arcs.get(unit.arc_cursor) {
                let arc = &self.network.arcs[arc_idx];
                unit.speed_mps =
                    unit.mode
                        .effective_speed_mps(arc.speed_limit_mps, arc.grade_pct, unit.loaded);
                let mut remaining_move = unit.speed_mps * self.dt;

                while remaining_move > 0.0 {
                    let Some(&curr_arc_idx) = unit.route_arcs.get(unit.arc_cursor) else {
                        break;
                    };
                    let curr_arc = &self.network.arcs[curr_arc_idx];
                    let dist_left = (curr_arc.length_m - unit.dist_on_arc_m).max(0.0);
                    if remaining_move < dist_left {
                        unit.dist_on_arc_m += remaining_move;
                        let frac = (unit.dist_on_arc_m / curr_arc.length_m).clamp(0.0, 1.0);
                        let pos = interpolate_3d(&curr_arc.shape, frac);
                        unit.x = pos[0];
                        unit.y = pos[1];
                        unit.z = pos[2];
                        remaining_move = 0.0;
                    } else {
                        remaining_move -= dist_left;
                        unit.current_node = curr_arc.to.clone();
                        unit.arc_cursor += 1;
                        unit.dist_on_arc_m = 0.0;
                        let end_pos = curr_arc.shape[curr_arc.shape.len() - 1];
                        unit.x = end_pos[0];
                        unit.y = end_pos[1];
                        unit.z = end_pos[2];

                        if unit.arc_cursor >= unit.route_arcs.len() {
                            if unit.mode == UnitMode::HaulTruck {
                                if unit.loaded {
                                    unit.loaded = false;
                                    unit.payload_t = 0.0;
                                    self.cycles.increment(unit.mode);
                                } else {
                                    unit.loaded = true;
                                    unit.payload_t = unit.mode.nominal_payload_t();
                                }
                            } else {
                                self.cycles.increment(unit.mode);
                            }
                            assign_next_route(&self.network, unit, &mut self.rng);
                        }
                    }
                }
            }

            frames.push(Frame {
                tick: self.tick,
                unit_id: unit.id,
                mode: unit.mode,
                x: round2(unit.x),
                y: round2(unit.y),
                z: round2(unit.z),
                speed_mps: round2(unit.speed_mps),
                payload_t: round2(unit.payload_t),
            });
        }

        db.insert_frames(&frames)?;
        self.total_frames += frames.len();
        Ok(())
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn units(&self) -> &[UnitState] {
        &self.units
    }

    pub fn summary(&self) -> SimSummary {
        SimSummary {
            tick: self.tick,
            sim_time_s: round2(self.tick as f64 * self.dt),
            units: self.unit_counts,
            cycles: self.cycles,
            frames: self.total_frames,
            intersections: self.intersections,
        }
    }

    pub fn state_hash(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.tick.to_le_bytes());
        for unit in &self.units {
            hasher.update(unit.id.to_le_bytes());
            hasher.update(unit.mode.as_str().as_bytes());
            hasher.update(round2(unit.x).to_bits().to_le_bytes());
            hasher.update(round2(unit.y).to_bits().to_le_bytes());
            hasher.update(round2(unit.z).to_bits().to_le_bytes());
            hasher.update(round2(unit.speed_mps).to_bits().to_le_bytes());
            hasher.update(round2(unit.payload_t).to_bits().to_le_bytes());
            hasher.update([u8::from(unit.loaded)]);
        }
        format!("{:x}", hasher.finalize())
    }
}

fn pick_start_node(network: &Network, mode: UnitMode, loaded: bool, rng: &mut Rng) -> String {
    if mode == UnitMode::HaulTruck {
        if loaded && !network.shovel_bays.is_empty() {
            return network.shovel_bays[rng.next_usize(network.shovel_bays.len())].clone();
        }
        if !loaded && !network.crusher_pockets.is_empty() {
            return network.crusher_pockets[rng.next_usize(network.crusher_pockets.len())].clone();
        }
    }
    network.drivable_nodes[rng.next_usize(network.drivable_nodes.len())].clone()
}

fn pick_goal_node(
    network: &Network,
    mode: UnitMode,
    loaded: bool,
    start: &str,
    rng: &mut Rng,
) -> String {
    if mode == UnitMode::HaulTruck {
        let candidates = if loaded && !network.crusher_pockets.is_empty() {
            &network.crusher_pockets
        } else if !loaded && !network.shovel_bays.is_empty() {
            &network.shovel_bays
        } else {
            &network.drivable_nodes
        };
        let choice = candidates[rng.next_usize(candidates.len())].clone();
        if choice != start {
            return choice;
        }
    }

    for _ in 0..8 {
        let candidate = &network.drivable_nodes[rng.next_usize(network.drivable_nodes.len())];
        if candidate != start {
            return candidate.clone();
        }
    }
    network
        .drivable_nodes
        .iter()
        .find(|node| node.as_str() != start)
        .cloned()
        .unwrap_or_else(|| start.to_string())
}

fn assign_next_route(network: &Network, unit: &mut UnitState, rng: &mut Rng) {
    let goal = pick_goal_node(network, unit.mode, unit.loaded, &unit.current_node, rng);
    if let Some(route) = shortest_route(network, &unit.current_node, &goal) {
        unit.route_arcs = route.arc_indices;
        unit.arc_cursor = 0;
        unit.dist_on_arc_m = 0.0;
    }
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}
