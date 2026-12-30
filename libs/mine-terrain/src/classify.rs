use serde::{Deserialize, Serialize};

use crate::dem::Tags;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layer {
    HaulRamp,
    BenchRoad,
    Switchback,
    SafetyBerm,
    LoadingBay,
    DumpPocket,
}

pub const LAYERS: [Layer; 6] = [
    Layer::HaulRamp,
    Layer::BenchRoad,
    Layer::Switchback,
    Layer::SafetyBerm,
    Layer::LoadingBay,
    Layer::DumpPocket,
];

impl Layer {
    pub fn as_str(self) -> &'static str {
        match self {
            Layer::HaulRamp => "haul_ramp",
            Layer::BenchRoad => "bench_road",
            Layer::Switchback => "switchback",
            Layer::SafetyBerm => "safety_berm",
            Layer::LoadingBay => "loading_bay",
            Layer::DumpPocket => "dump_pocket",
        }
    }

    pub fn is_drivable(self) -> bool {
        !matches!(self, Layer::SafetyBerm)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RightOfWay {
    HaulPriority,
    YieldToLoaded,
    FourWayStop,
    BayEntry,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoadAttributes {
    pub lanes: u8,
    pub width_m: f64,
    pub speed_limit_kmh: f64,
    pub superelevation_pct: f64,
    pub right_of_way: RightOfWay,
    pub bench_level: Option<u32>,
}

pub fn classify_segment(tags: &Tags) -> Vec<Layer> {
    let mut layers = Vec::new();
    match tags.get("kind").map(String::as_str) {
        Some("haul_ramp") => layers.push(Layer::HaulRamp),
        Some("bench_road") => layers.push(Layer::BenchRoad),
        Some("switchback") => layers.push(Layer::Switchback),
        Some("safety_berm") => layers.push(Layer::SafetyBerm),
        Some("loading_bay") => layers.push(Layer::LoadingBay),
        Some("dump_pocket") => layers.push(Layer::DumpPocket),
        _ => {}
    }

    if tags.get("berm").map(String::as_str) == Some("yes")
        && !layers.is_empty()
        && !layers.contains(&Layer::SafetyBerm)
    {
        layers.push(Layer::SafetyBerm);
    }

    layers
}

pub fn road_attributes(tags: &Tags, layer: Layer) -> RoadAttributes {
    let default_lanes = match layer {
        Layer::HaulRamp | Layer::BenchRoad => 2,
        Layer::Switchback | Layer::LoadingBay | Layer::DumpPocket => 2,
        Layer::SafetyBerm => 0,
    };
    let default_width = match layer {
        Layer::HaulRamp => 34.0,
        Layer::BenchRoad => 30.0,
        Layer::Switchback => 42.0,
        Layer::LoadingBay | Layer::DumpPocket => 48.0,
        Layer::SafetyBerm => 4.5,
    };
    let default_speed = match layer {
        Layer::HaulRamp => 40.0,
        Layer::BenchRoad => 50.0,
        Layer::Switchback => 20.0,
        Layer::LoadingBay | Layer::DumpPocket => 15.0,
        Layer::SafetyBerm => 0.0,
    };
    let default_row = match layer {
        Layer::HaulRamp => RightOfWay::HaulPriority,
        Layer::BenchRoad => RightOfWay::YieldToLoaded,
        Layer::Switchback => RightOfWay::YieldToLoaded,
        Layer::LoadingBay | Layer::DumpPocket => RightOfWay::BayEntry,
        Layer::SafetyBerm => RightOfWay::HaulPriority,
    };

    let lanes = tags
        .get("lanes")
        .and_then(|val| val.parse::<u8>().ok())
        .unwrap_or(default_lanes);
    let width_m = tags
        .get("width_m")
        .and_then(|val| val.parse::<f64>().ok())
        .filter(|val| val.is_finite() && *val > 0.0)
        .unwrap_or(default_width);
    let speed_limit_kmh = tags
        .get("speed_limit_kmh")
        .and_then(|val| val.parse::<f64>().ok())
        .filter(|val| val.is_finite() && *val >= 0.0)
        .unwrap_or(default_speed);
    let superelevation_pct = tags
        .get("superelevation_pct")
        .and_then(|val| val.parse::<f64>().ok())
        .filter(|val| val.is_finite())
        .unwrap_or(0.0);
    let right_of_way = match tags.get("right_of_way").map(String::as_str) {
        Some("haul_priority") => RightOfWay::HaulPriority,
        Some("yield_to_loaded") => RightOfWay::YieldToLoaded,
        Some("four_way_stop") => RightOfWay::FourWayStop,
        Some("bay_entry") => RightOfWay::BayEntry,
        _ => default_row,
    };
    let bench_level = tags
        .get("bench_level")
        .and_then(|val| val.parse::<u32>().ok());

    RoadAttributes {
        lanes,
        width_m,
        speed_limit_kmh,
        superelevation_pct,
        right_of_way,
        bench_level,
    }
}
