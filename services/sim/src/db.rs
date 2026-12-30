use rusqlite::{params, Connection};
use serde::Serialize;

use crate::map::MineMap;
use crate::modes::UnitMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Counts {
    pub nodes: usize,
    pub edges: usize,
    pub frames: usize,
}

#[derive(Debug, Clone)]
pub struct Frame {
    pub tick: u64,
    pub unit_id: u32,
    pub mode: UnitMode,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub speed_mps: f64,
    pub payload_t: f64,
}

pub struct SimDatabase {
    conn: Connection,
    intersections: usize,
    elevation_range_m: [f64; 2],
}

impl SimDatabase {
    pub fn open() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|err| err.to_string())?;
        conn.execute_batch(
            "CREATE TABLE nodes (
                id TEXT PRIMARY KEY,
                x REAL NOT NULL,
                y REAL NOT NULL,
                z REAL NOT NULL,
                intersection INTEGER NOT NULL,
                switchback INTEGER NOT NULL,
                shovel_bay INTEGER NOT NULL,
                crusher_pocket INTEGER NOT NULL
            );
            CREATE TABLE edges (
                id TEXT PRIMARY KEY,
                layer TEXT NOT NULL,
                from_node TEXT NOT NULL,
                to_node TEXT NOT NULL,
                length_m REAL NOT NULL,
                grade_pct REAL NOT NULL,
                berm_height_m REAL NOT NULL
            );
            CREATE TABLE frames (
                tick INTEGER NOT NULL,
                unit_id INTEGER NOT NULL,
                mode TEXT NOT NULL,
                x REAL NOT NULL,
                y REAL NOT NULL,
                z REAL NOT NULL,
                speed_mps REAL NOT NULL,
                payload_t REAL NOT NULL
            );
            CREATE INDEX idx_frames_tick ON frames (tick);",
        )
        .map_err(|err| err.to_string())?;

        Ok(Self {
            conn,
            intersections: 0,
            elevation_range_m: [0.0, 0.0],
        })
    }

    pub fn insert_map(&mut self, map: &MineMap) -> Result<(), String> {
        let tx = self.conn.transaction().map_err(|err| err.to_string())?;
        {
            let mut node_stmt = tx
                .prepare(
                    "INSERT INTO nodes (id, x, y, z, intersection, switchback, shovel_bay, crusher_pocket)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                )
                .map_err(|err| err.to_string())?;
            for node in &map.nodes {
                node_stmt
                    .execute(params![
                        node.id,
                        node.x,
                        node.y,
                        node.z,
                        i32::from(node.intersection),
                        i32::from(node.switchback),
                        i32::from(node.shovel_bay),
                        i32::from(node.crusher_pocket),
                    ])
                    .map_err(|err| err.to_string())?;
            }

            let mut edge_stmt = tx
                .prepare(
                    "INSERT INTO edges (id, layer, from_node, to_node, length_m, grade_pct, berm_height_m)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                )
                .map_err(|err| err.to_string())?;
            for edge in &map.edges {
                edge_stmt
                    .execute(params![
                        edge.id,
                        edge.layer.as_str(),
                        edge.from,
                        edge.to,
                        edge.length_m,
                        edge.grade_pct,
                        edge.berm_height_m,
                    ])
                    .map_err(|err| err.to_string())?;
            }
        }
        tx.commit().map_err(|err| err.to_string())?;
        self.intersections = map.stats.intersections;
        self.elevation_range_m = [map.stats.min_elevation_m, map.stats.max_elevation_m];
        Ok(())
    }

    pub fn insert_frames(&mut self, frames: &[Frame]) -> Result<(), String> {
        let tx = self.conn.transaction().map_err(|err| err.to_string())?;
        {
            let mut stmt = tx
                .prepare(
                    "INSERT INTO frames (tick, unit_id, mode, x, y, z, speed_mps, payload_t)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                )
                .map_err(|err| err.to_string())?;
            for frame in frames {
                stmt.execute(params![
                    frame.tick as i64,
                    frame.unit_id as i64,
                    frame.mode.as_str(),
                    frame.x,
                    frame.y,
                    frame.z,
                    frame.speed_mps,
                    frame.payload_t,
                ])
                .map_err(|err| err.to_string())?;
            }
        }
        tx.commit().map_err(|err| err.to_string())?;
        Ok(())
    }

    pub fn prune_frames_before(&mut self, min_tick: u64) -> Result<(), String> {
        self.conn
            .execute(
                "DELETE FROM frames WHERE tick < ?1",
                params![min_tick as i64],
            )
            .map_err(|err| err.to_string())?;
        Ok(())
    }

    pub fn counts(&self) -> Result<Counts, String> {
        let nodes: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM nodes", [], |row| row.get(0))
            .map_err(|err| err.to_string())?;
        let edges: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM edges", [], |row| row.get(0))
            .map_err(|err| err.to_string())?;
        let frames: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM frames", [], |row| row.get(0))
            .map_err(|err| err.to_string())?;
        Ok(Counts {
            nodes: nodes as usize,
            edges: edges as usize,
            frames: frames as usize,
        })
    }

    pub fn intersection_count(&self) -> usize {
        self.intersections
    }

    pub fn elevation_range_m(&self) -> [f64; 2] {
        self.elevation_range_m
    }
}
