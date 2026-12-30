use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnitMode {
    HaulTruck,
    LightVehicle,
    Grader,
    WaterTruck,
}

pub const UNIT_MODES: [UnitMode; 4] = [
    UnitMode::HaulTruck,
    UnitMode::LightVehicle,
    UnitMode::Grader,
    UnitMode::WaterTruck,
];

impl UnitMode {
    pub fn as_str(self) -> &'static str {
        match self {
            UnitMode::HaulTruck => "haul_truck",
            UnitMode::LightVehicle => "light_vehicle",
            UnitMode::Grader => "grader",
            UnitMode::WaterTruck => "water_truck",
        }
    }

    pub fn nominal_speed_mps(self) -> f64 {
        match self {
            UnitMode::HaulTruck => 12.5,
            UnitMode::LightVehicle => 15.0,
            UnitMode::Grader => 7.5,
            UnitMode::WaterTruck => 9.5,
        }
    }

    pub fn nominal_payload_t(self) -> f64 {
        match self {
            UnitMode::HaulTruck => 400.0,
            UnitMode::WaterTruck => 80.0,
            UnitMode::LightVehicle | UnitMode::Grader => 0.0,
        }
    }

    pub fn effective_speed_mps(self, limit_mps: f64, grade_pct: f64, loaded: bool) -> f64 {
        let base = self.nominal_speed_mps().min(limit_mps.max(2.0));
        let factor = match self {
            UnitMode::HaulTruck => {
                if grade_pct > 2.0 {
                    if loaded {
                        0.45
                    } else {
                        0.78
                    }
                } else if grade_pct < -2.0 {
                    if loaded {
                        0.60
                    } else {
                        0.82
                    }
                } else if loaded {
                    0.88
                } else {
                    1.0
                }
            }
            UnitMode::WaterTruck => {
                if grade_pct.abs() > 2.0 {
                    0.68
                } else {
                    0.95
                }
            }
            UnitMode::Grader => 0.9,
            UnitMode::LightVehicle => 1.0,
        };
        (base * factor).max(2.5)
    }
}
