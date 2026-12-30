use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use serde_json::Value;
use sim::db::SimDatabase;
use sim::map::load_map;
use sim::server::{start_server, ServerOptions};
use sim::simulation::{SimOptions, Simulation, UnitCounts};

const USAGE: &str = "usage: sim demo --graph <file> [--static <dir>] [--port 8080] [--host 127.0.0.1] [--seed 42] [--haul-trucks 12] [--light-vehicles 8] [--graders 2] [--water-trucks 2] [--headless --ticks N]\n";
const TICK_S: f64 = 0.1;
const TICK_MS: u64 = 100;
const KEEP_TICKS: u64 = 600;

struct CliOptions {
    graph: String,
    static_dir: Option<PathBuf>,
    host: String,
    port: u16,
    seed: u32,
    haul_trucks: usize,
    light_vehicles: usize,
    graders: usize,
    water_trucks: usize,
    headless: bool,
    ticks: Option<usize>,
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let code = run(&args);
    process::exit(code);
}

fn run(args: &[String]) -> i32 {
    let options = match parse_args(args) {
        Ok(opts) => opts,
        Err(msg) => {
            if msg.is_empty() {
                eprint!("{USAGE}");
            } else {
                eprint!("sim: {msg}\n{USAGE}");
            }
            return 1;
        }
    };

    let raw_json = match fs::read_to_string(&options.graph) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("sim: {err}");
            return 1;
        }
    };
    let parsed_json: Value = match serde_json::from_str(&raw_json) {
        Ok(val) => val,
        Err(err) => {
            eprintln!("sim: {err}");
            return 1;
        }
    };
    let map = match load_map(&parsed_json) {
        Ok(map) => map,
        Err(err) => {
            eprintln!("sim: {err}");
            return 1;
        }
    };

    let mut db = match SimDatabase::open() {
        Ok(db) => db,
        Err(err) => {
            eprintln!("sim: {err}");
            return 1;
        }
    };
    if let Err(err) = db.insert_map(&map) {
        eprintln!("sim: {err}");
        return 1;
    }

    let counts = UnitCounts {
        haul_truck: options.haul_trucks,
        light_vehicle: options.light_vehicles,
        grader: options.graders,
        water_truck: options.water_trucks,
    };

    let mut simulation = match Simulation::new(
        SimOptions {
            map: &map,
            seed: options.seed,
            dt: TICK_S,
            counts,
        },
        &db,
    ) {
        Ok(sim) => sim,
        Err(err) => {
            eprintln!("sim: {err}");
            return 1;
        }
    };

    println!(
        "mine map {} ({}): {} nodes, {} edges, {} intersections, elevation {:.0}..{:.0}m",
        map.name,
        map.source,
        map.nodes.len(),
        map.edges.len(),
        db.intersection_count(),
        map.stats.min_elevation_m,
        map.stats.max_elevation_m
    );

    if options.headless {
        let ticks = options.ticks.unwrap_or(0);
        for _ in 0..ticks {
            if let Err(err) = simulation.step(&mut db) {
                eprintln!("sim: {err}");
                return 1;
            }
        }
        let summary = simulation.summary();
        println!("fleet {}", format_counts(summary.units));
        println!(
            "ticks {} ({:.1} s simulated), frames {}",
            summary.tick, summary.sim_time_s, summary.frames
        );
        println!("cycles completed {}", format_counts(summary.cycles));
        println!("state hash {}", simulation.state_hash());
        return 0;
    }

    if let Some(ref static_dir) = options.static_dir {
        if !static_dir.join("index.html").is_file() {
            eprintln!(
                "sim: static folder {} has no index.html",
                static_dir.display()
            );
            return 1;
        }
    }

    let unit_summary = simulation.summary().units;
    let server = match start_server(ServerOptions {
        map,
        db,
        sim: simulation,
        host: options.host,
        port: options.port,
        tick_ms: TICK_MS,
        keep_ticks: KEEP_TICKS,
        static_dir: options.static_dir,
    }) {
        Ok(server) => server,
        Err(err) => {
            eprintln!("sim: {err}");
            return 1;
        }
    };

    println!("fleet {}", format_counts(unit_summary));
    println!("demo running at {} (Ctrl+C to stop)", server.url);

    let shutdown = Arc::new(AtomicBool::new(false));
    while !shutdown.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(250));
    }
    server.close();
    0
}

fn parse_args(args: &[String]) -> Result<CliOptions, String> {
    let Some(command) = args.first().map(String::as_str) else {
        return Err(String::new());
    };
    if command != "demo" {
        return Err(String::new());
    }

    let mut options = CliOptions {
        graph: String::new(),
        static_dir: None,
        host: "127.0.0.1".to_string(),
        port: 8080,
        seed: 42,
        haul_trucks: 12,
        light_vehicles: 8,
        graders: 2,
        water_trucks: 2,
        headless: false,
        ticks: None,
    };

    let mut index = 1;
    while index < args.len() {
        let flag = &args[index];
        if flag == "--headless" {
            options.headless = true;
            index += 1;
            continue;
        }
        let Some(value) = args.get(index + 1) else {
            return Err(String::new());
        };
        if !flag.starts_with("--") {
            return Err(String::new());
        }
        let name = &flag[2..];
        match name {
            "graph" => options.graph = value.clone(),
            "host" => options.host = value.clone(),
            "static" => options.static_dir = Some(PathBuf::from(value)),
            "port" => options.port = parse_whole(name, value)? as u16,
            "seed" => options.seed = parse_whole(name, value)? as u32,
            "haul-trucks" => options.haul_trucks = parse_whole(name, value)?,
            "light-vehicles" => options.light_vehicles = parse_whole(name, value)?,
            "graders" => options.graders = parse_whole(name, value)?,
            "water-trucks" => options.water_trucks = parse_whole(name, value)?,
            "ticks" => options.ticks = Some(parse_whole(name, value)?),
            _ => return Err(format!("unknown option {flag}")),
        }
        index += 2;
    }

    if options.graph.is_empty() {
        return Err(String::new());
    }
    if options.headless && options.ticks.is_none() {
        return Err("--headless needs --ticks N".to_string());
    }
    Ok(options)
}

fn parse_whole(name: &str, value: &str) -> Result<usize, String> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!("--{name} must be a whole number, got {value}"));
    }
    value
        .parse::<usize>()
        .map_err(|_| format!("--{name} must be a whole number, got {value}"))
}

fn format_counts(counts: UnitCounts) -> String {
    format!(
        "haul_truck {}, light_vehicle {}, grader {}, water_truck {}",
        counts.haul_truck, counts.light_vehicle, counts.grader, counts.water_truck
    )
}
