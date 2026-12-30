pub mod classify;
pub mod dem;
pub mod map;
pub mod terrain;
pub mod validate;
pub mod xml;

pub use classify::{classify_segment, road_attributes, Layer, RightOfWay, RoadAttributes, LAYERS};
pub use dem::{
    parse_mine_plan, ContourLine, MineDocument, MineSegment, PitNode, SurveyPoint, Tags,
};
pub use map::{build_mine_map, BuildOptions, MapEdge, MapNode, MapStats, MineMap, SCHEMA};
pub use terrain::{build_terrain_mesh, TerrainMesh};
pub use validate::validate_mine_map;
pub use xml::{parse_xml, XmlElement, XmlSyntaxError};
