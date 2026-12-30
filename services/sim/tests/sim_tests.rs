use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use mine_terrain::{build_mine_map, parse_mine_plan, BuildOptions, MineMap};
use sim::db::SimDatabase;
use sim::modes::UnitMode;
use sim::server::{start_server, ServerOptions};
use sim::simulation::{SimOptions, Simulation, UnitCounts};

fn load_fixture_map() -> MineMap {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../libs/mine-terrain/fixtures/open_pit.mine.xml");
    let xml = fs::read_to_string(fixture).expect("mine fixture readable");
    let doc = parse_mine_plan(&xml).expect("mine plan parses");
    build_mine_map(
        &doc,
        &BuildOptions {
            source: "open_pit.mine.xml".to_string(),
        },
    )
}

#[test]
fn deterministic_simulation_produces_identical_state_hashes() {
    let map = load_fixture_map();
    let counts = UnitCounts {
        haul_truck: 8,
        light_vehicle: 4,
        grader: 2,
        water_truck: 2,
    };

    let run_once = || {
        let mut db = SimDatabase::open().expect("db opens");
        db.insert_map(&map).expect("map inserts");
        let mut sim = Simulation::new(
            SimOptions {
                map: &map,
                seed: 42,
                dt: 0.1,
                counts,
            },
            &db,
        )
        .expect("sim builds");
        for _ in 0..200 {
            sim.step(&mut db).expect("step succeeds");
        }
        (
            sim.state_hash(),
            sim.summary(),
            db.counts().expect("counts"),
        )
    };

    let (hash_a, summary_a, counts_a) = run_once();
    let (hash_b, summary_b, counts_b) = run_once();

    assert_eq!(hash_a, hash_b);
    assert_eq!(summary_a.tick, 200);
    assert_eq!(summary_a.frames, 200 * 16);
    assert_eq!(summary_a.frames, summary_b.frames);
    assert_eq!(counts_a.frames, 200 * 16);
    assert_eq!(counts_a, counts_b);
}

#[test]
fn loaded_haul_truck_climbs_slower_than_empty_haul_truck() {
    let loaded_uphill = UnitMode::HaulTruck.effective_speed_mps(11.0, 8.0, true);
    let empty_uphill = UnitMode::HaulTruck.effective_speed_mps(11.0, 8.0, false);
    assert!(loaded_uphill < empty_uphill);
}

#[test]
fn http_server_serves_map_state_and_summary() {
    let map = load_fixture_map();
    let mut db = SimDatabase::open().expect("db opens");
    db.insert_map(&map).expect("map inserts");
    let sim = Simulation::new(
        SimOptions {
            map: &map,
            seed: 7,
            dt: 0.1,
            counts: UnitCounts {
                haul_truck: 4,
                light_vehicle: 2,
                grader: 1,
                water_truck: 1,
            },
        },
        &db,
    )
    .expect("sim builds");

    let server = start_server(ServerOptions {
        map,
        db,
        sim,
        host: "127.0.0.1".to_string(),
        port: 0,
        tick_ms: 25,
        keep_ticks: 100,
        static_dir: None,
    })
    .expect("server starts");

    thread::sleep(Duration::from_millis(80));

    let addr = server.url.trim_start_matches("http://");
    let mut stream = TcpStream::connect(addr).expect("tcp connects");
    stream
        .write_all(b"GET /api/summary HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .expect("writes request");
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .expect("reads response");

    assert!(response.contains("200 OK"));
    assert!(response.contains("elevationRangeM"));
    assert!(response.contains("haulTruck"));

    server.close();
}
