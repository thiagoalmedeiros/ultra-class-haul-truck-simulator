use std::fs;
use std::path::PathBuf;

use mine_terrain::{
    build_mine_map, parse_mine_plan, parse_xml, validate_mine_map, BuildOptions, Layer, SCHEMA,
};

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/open_pit.mine.xml")
}

#[test]
fn parses_and_validates_open_pit_fixture() {
    let xml_text = fs::read_to_string(fixture_path()).expect("fixture readable");
    let doc = parse_mine_plan(&xml_text).expect("mine plan parses");
    let mine_map = build_mine_map(
        &doc,
        &BuildOptions {
            source: "open_pit.mine.xml".to_string(),
        },
    );

    assert_eq!(mine_map.schema, SCHEMA);
    assert_eq!(validate_mine_map(&mine_map), Vec::<String>::new());
    assert!(mine_map.warnings.is_empty());
    assert!(mine_map.stats.nodes >= 15);
    assert!(mine_map.stats.intersections >= 4);
    assert_eq!(mine_map.stats.switchbacks, 2);
    assert_eq!(mine_map.stats.loading_bays, 2);
    assert_eq!(mine_map.stats.dump_pockets, 2);
    assert_eq!(mine_map.stats.min_elevation_m, 1120.0);
    assert_eq!(mine_map.stats.max_elevation_m, 1204.0);
    assert!(mine_map.stats.max_grade_pct > 2.0 && mine_map.stats.max_grade_pct <= 12.0);
    assert!(*mine_map.stats.edges_by_layer.get(&Layer::HaulRamp).unwrap() > 0);
    assert!(
        *mine_map
            .stats
            .edges_by_layer
            .get(&Layer::SafetyBerm)
            .unwrap()
            > 0
    );
    assert!(
        *mine_map
            .stats
            .edges_by_layer
            .get(&Layer::Switchback)
            .unwrap()
            > 0
    );
    assert!(
        *mine_map
            .stats
            .edges_by_layer
            .get(&Layer::LoadingBay)
            .unwrap()
            > 0
    );
    assert!(
        *mine_map
            .stats
            .edges_by_layer
            .get(&Layer::DumpPocket)
            .unwrap()
            > 0
    );
}

#[test]
fn interpolates_terrain_elevation_between_rim_and_floor() {
    let xml_text = fs::read_to_string(fixture_path()).expect("fixture readable");
    let doc = parse_mine_plan(&xml_text).expect("mine plan parses");
    let mine_map = build_mine_map(
        &doc,
        &BuildOptions {
            source: "open_pit.mine.xml".to_string(),
        },
    );

    let rim_elevation = mine_map.terrain.sample_elevation(0.0, 0.0);
    let floor_elevation = mine_map.terrain.sample_elevation(1100.0, 910.0);
    assert!(rim_elevation > floor_elevation + 50.0);
    assert!(mine_map.terrain.rows > 5 && mine_map.terrain.cols > 5);
}

#[test]
fn rejects_malformed_xml_and_non_mine_root() {
    assert!(parse_xml("<mine><unclosed></mine>").is_err());
    assert!(parse_mine_plan("<osm version=\"0.6\"/>").is_err());
}

#[test]
fn records_warning_for_missing_node_reference() {
    let xml = r#"
<mine name="Test Pit" grid_cell_m="100">
  <node id="a" x="0" y="0" z="1000" />
  <node id="b" x="100" y="0" z="1008" />
  <segment id="1" kind="haul_ramp">
    <nd ref="a" />
    <nd ref="missing_node" />
    <nd ref="b" />
  </segment>
</mine>
"#;
    let doc = parse_mine_plan(xml).expect("parses");
    let mine_map = build_mine_map(
        &doc,
        &BuildOptions {
            source: "inline.xml".to_string(),
        },
    );
    assert_eq!(mine_map.warnings.len(), 1);
    assert_eq!(mine_map.edges.len(), 1);
    assert!((mine_map.edges[0].grade_pct - 8.0).abs() < 0.05);
}
