use serde::{Deserialize, Serialize};

use crate::dem::{MineDocument, SurveyPoint};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerrainMesh {
    pub cell_size_m: f64,
    pub origin_x: f64,
    pub origin_y: f64,
    pub cols: usize,
    pub rows: usize,
    pub elevations_m: Vec<f64>,
    pub min_elevation_m: f64,
    pub max_elevation_m: f64,
    pub max_slope_pct: f64,
}

impl TerrainMesh {
    pub fn sample_elevation(&self, x_coord: f64, y_coord: f64) -> f64 {
        if self.cols == 0 || self.rows == 0 || self.elevations_m.is_empty() {
            return 0.0;
        }
        let fx = ((x_coord - self.origin_x) / self.cell_size_m)
            .clamp(0.0, (self.cols.saturating_sub(1)) as f64);
        let fy = ((y_coord - self.origin_y) / self.cell_size_m)
            .clamp(0.0, (self.rows.saturating_sub(1)) as f64);
        let c0 = fx.floor() as usize;
        let r0 = fy.floor() as usize;
        let c1 = (c0 + 1).min(self.cols - 1);
        let r1 = (r0 + 1).min(self.rows - 1);
        let tx = fx - c0 as f64;
        let ty = fy - r0 as f64;

        let z00 = self.elevations_m[r0 * self.cols + c0];
        let z10 = self.elevations_m[r0 * self.cols + c1];
        let z01 = self.elevations_m[r1 * self.cols + c0];
        let z11 = self.elevations_m[r1 * self.cols + c1];

        let top = z00 + (z10 - z00) * tx;
        let bottom = z01 + (z11 - z01) * tx;
        round2(top + (bottom - top) * ty)
    }
}

pub fn build_terrain_mesh(doc: &MineDocument, bounds: [f64; 4]) -> TerrainMesh {
    let mut samples: Vec<SurveyPoint> = doc.survey_points.clone();
    for contour in &doc.contours {
        for point in &contour.points {
            samples.push(SurveyPoint {
                x: point[0],
                y: point[1],
                z: contour.elevation_m,
            });
        }
    }
    for node in doc.nodes.values() {
        samples.push(SurveyPoint {
            x: node.x,
            y: node.y,
            z: node.z,
        });
    }

    let cell_size_m = doc.grid_cell_m;
    let [min_x, min_y, max_x, max_y] = bounds;
    let span_x = (max_x - min_x).max(cell_size_m);
    let span_y = (max_y - min_y).max(cell_size_m);
    let cols = ((span_x / cell_size_m).ceil() as usize).max(1) + 1;
    let rows = ((span_y / cell_size_m).ceil() as usize).max(1) + 1;

    let mut elevations_m = Vec::with_capacity(rows * cols);
    let mut min_elevation_m = f64::INFINITY;
    let mut max_elevation_m = f64::NEG_INFINITY;

    for row in 0..rows {
        let y_coord = min_y + row as f64 * cell_size_m;
        for col in 0..cols {
            let x_coord = min_x + col as f64 * cell_size_m;
            let elevation = round2(interpolate_idw(&samples, x_coord, y_coord));
            if elevation < min_elevation_m {
                min_elevation_m = elevation;
            }
            if elevation > max_elevation_m {
                max_elevation_m = elevation;
            }
            elevations_m.push(elevation);
        }
    }

    if !min_elevation_m.is_finite() {
        min_elevation_m = 0.0;
        max_elevation_m = 0.0;
    }

    let max_slope_pct = compute_max_slope_pct(&elevations_m, rows, cols, cell_size_m);

    TerrainMesh {
        cell_size_m,
        origin_x: round2(min_x),
        origin_y: round2(min_y),
        cols,
        rows,
        elevations_m,
        min_elevation_m,
        max_elevation_m,
        max_slope_pct,
    }
}

fn interpolate_idw(samples: &[SurveyPoint], x_coord: f64, y_coord: f64) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let mut weighted_sum = 0.0;
    let mut weight_total = 0.0;

    for sample in samples {
        let dx = sample.x - x_coord;
        let dy = sample.y - y_coord;
        let dist_sq = dx * dx + dy * dy;
        if dist_sq < 1e-6 {
            return sample.z;
        }
        let weight = 1.0 / dist_sq;
        weighted_sum += weight * sample.z;
        weight_total += weight;
    }

    if weight_total > 0.0 {
        weighted_sum / weight_total
    } else {
        0.0
    }
}

fn compute_max_slope_pct(elevations: &[f64], rows: usize, cols: usize, cell_size_m: f64) -> f64 {
    let mut max_slope = 0.0_f64;
    for row in 0..rows {
        for col in 0..cols {
            let current = elevations[row * cols + col];
            if col + 1 < cols {
                let right = elevations[row * cols + col + 1];
                let slope = ((right - current).abs() / cell_size_m) * 100.0;
                if slope > max_slope {
                    max_slope = slope;
                }
            }
            if row + 1 < rows {
                let down = elevations[(row + 1) * cols + col];
                let slope = ((down - current).abs() / cell_size_m) * 100.0;
                if slope > max_slope {
                    max_slope = slope;
                }
            }
        }
    }
    round2(max_slope)
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}
