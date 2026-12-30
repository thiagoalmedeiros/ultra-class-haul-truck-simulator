pub use mine_terrain::{Layer, MapEdge, MapNode, MineMap, RoadAttributes};

use mine_terrain::validate_mine_map;
use serde_json::Value;

pub fn load_map(value: &Value) -> Result<MineMap, String> {
    let map: MineMap =
        serde_json::from_value(value.clone()).map_err(|err| format!("invalid mine map: {err}"))?;
    let errors = validate_mine_map(&map);
    if !errors.is_empty() {
        return Err(format!("mine map validation failed: {}", errors.join("; ")));
    }
    Ok(map)
}
