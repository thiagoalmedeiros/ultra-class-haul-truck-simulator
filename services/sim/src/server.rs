use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde::Serialize;
use tiny_http::{Header, Method, Response, Server};

use crate::db::{Counts, SimDatabase};
use crate::map::MineMap;
use crate::modes::UnitMode;
use crate::simulation::{Simulation, UnitCounts};

pub struct ServerOptions {
    pub map: MineMap,
    pub db: SimDatabase,
    pub sim: Simulation,
    pub host: String,
    pub port: u16,
    pub tick_ms: u64,
    pub keep_ticks: u64,
    pub static_dir: Option<PathBuf>,
}

pub struct DemoServer {
    pub url: String,
    stop: Arc<AtomicBool>,
    server: Arc<Server>,
    http_thread: Option<JoinHandle<()>>,
    tick_thread: Option<JoinHandle<()>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PublicUnit {
    id: u32,
    mode: UnitMode,
    x: f64,
    y: f64,
    z: f64,
    speed_mps: f64,
    payload_t: f64,
    loaded: bool,
}

#[derive(Serialize)]
struct StatePayload {
    tick: u64,
    units: Vec<PublicUnit>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryPayload {
    tick: u64,
    sim_time_s: f64,
    units: UnitCounts,
    cycles: UnitCounts,
    frames: usize,
    intersections: usize,
    elevation_range_m: [f64; 2],
    database: DatabasePayload,
}

#[derive(Serialize)]
struct DatabasePayload {
    location: String,
    #[serde(flatten)]
    counts: Counts,
}

const API_HINT: &str = "Simulation API: /api/map, /api/state, /api/summary\n";

struct AppState {
    db: SimDatabase,
    sim: Simulation,
}

pub fn start_server(options: ServerOptions) -> Result<DemoServer, String> {
    let addr = format!("{}:{}", options.host, options.port);
    let server = Arc::new(Server::http(&addr).map_err(|err| err.to_string())?);
    let bound_addr = server
        .server_addr()
        .to_ip()
        .ok_or_else(|| "failed to read bound address".to_string())?;
    let url = format!("http://{}:{}", options.host, bound_addr.port());

    let map_json = Arc::new(serde_json::to_string(&options.map).map_err(|err| err.to_string())?);
    let static_root = options
        .static_dir
        .map(|dir| fs::canonicalize(dir).map_err(|err| err.to_string()))
        .transpose()?;

    let state = Arc::new(Mutex::new(AppState {
        db: options.db,
        sim: options.sim,
    }));
    let stop = Arc::new(AtomicBool::new(false));

    let tick_state = Arc::clone(&state);
    let tick_stop = Arc::clone(&stop);
    let tick_ms = options.tick_ms;
    let keep_ticks = options.keep_ticks;
    let tick_thread = thread::spawn(move || {
        while !tick_stop.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(tick_ms));
            if tick_stop.load(Ordering::Relaxed) {
                break;
            }
            if let Ok(mut guard) = tick_state.lock() {
                let AppState {
                    ref mut db,
                    ref mut sim,
                } = *guard;
                if sim.step(db).is_ok() && sim.tick() > keep_ticks {
                    let _ = db.prune_frames_before(sim.tick() - keep_ticks);
                }
            }
        }
    });

    let http_server = Arc::clone(&server);
    let http_state = Arc::clone(&state);
    let http_stop = Arc::clone(&stop);
    let http_thread = thread::spawn(move || {
        while !http_stop.load(Ordering::Relaxed) {
            let Ok(Some(request)) = http_server.recv_timeout(Duration::from_millis(100)) else {
                continue;
            };
            if request.method() != &Method::Get {
                let _ = request
                    .respond(Response::from_string("Method Not Allowed").with_status_code(405));
                continue;
            }
            let path = request.url().split('?').next().unwrap_or("/").to_string();
            match path.as_str() {
                "/api/map" => {
                    let response = json_response(map_json.as_str());
                    let _ = request.respond(response);
                }
                "/api/state" => {
                    let body = if let Ok(guard) = http_state.lock() {
                        let units = guard
                            .sim
                            .units()
                            .iter()
                            .map(|unit| PublicUnit {
                                id: unit.id,
                                mode: unit.mode,
                                x: round2(unit.x),
                                y: round2(unit.y),
                                z: round2(unit.z),
                                speed_mps: round2(unit.speed_mps),
                                payload_t: round2(unit.payload_t),
                                loaded: unit.loaded,
                            })
                            .collect();
                        serde_json::to_string(&StatePayload {
                            tick: guard.sim.tick(),
                            units,
                        })
                        .unwrap_or_else(|_| "{}".to_string())
                    } else {
                        "{}".to_string()
                    };
                    let _ = request.respond(json_response(&body));
                }
                "/api/summary" => {
                    let body = if let Ok(guard) = http_state.lock() {
                        let summary = guard.sim.summary();
                        let counts = guard.db.counts().unwrap_or(Counts {
                            nodes: 0,
                            edges: 0,
                            frames: 0,
                        });
                        serde_json::to_string(&SummaryPayload {
                            tick: summary.tick,
                            sim_time_s: summary.sim_time_s,
                            units: summary.units,
                            cycles: summary.cycles,
                            frames: summary.frames,
                            intersections: summary.intersections,
                            elevation_range_m: guard.db.elevation_range_m(),
                            database: DatabasePayload {
                                location: ":memory:".to_string(),
                                counts,
                            },
                        })
                        .unwrap_or_else(|_| "{}".to_string())
                    } else {
                        "{}".to_string()
                    };
                    let _ = request.respond(json_response(&body));
                }
                _ => {
                    if let Some(ref root) = static_root {
                        serve_static(request, root, &path);
                    } else {
                        let _ = request.respond(Response::from_string(API_HINT));
                    }
                }
            }
        }
    });

    Ok(DemoServer {
        url,
        stop,
        server,
        http_thread: Some(http_thread),
        tick_thread: Some(tick_thread),
    })
}

impl DemoServer {
    pub fn close(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.server.unblock();
        if let Some(handle) = self.http_thread.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.tick_thread.take() {
            let _ = handle.join();
        }
    }
}

fn json_response(body: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    let mut response = Response::from_string(body);
    if let Ok(header) = Header::from_bytes(
        &b"Content-Type"[..],
        &b"application/json; charset=utf-8"[..],
    ) {
        response.add_header(header);
    }
    response
}

fn serve_static(request: tiny_http::Request, root: &Path, req_path: &str) {
    let trimmed = req_path.trim_start_matches('/');
    let rel_path = if trimmed.is_empty() {
        PathBuf::from("index.html")
    } else {
        PathBuf::from(trimmed)
    };

    if rel_path
        .components()
        .any(|comp| matches!(comp, Component::ParentDir | Component::RootDir))
    {
        let _ = request.respond(Response::from_string("Forbidden").with_status_code(403));
        return;
    }

    let candidate = root.join(&rel_path);
    let target = if candidate.is_file() {
        candidate
    } else {
        root.join("index.html")
    };

    match fs::read(&target) {
        Ok(bytes) => {
            let mime = content_type(&target);
            let mut response = Response::from_data(bytes);
            if let Ok(header) = Header::from_bytes(&b"Content-Type"[..], mime.as_bytes()) {
                response.add_header(header);
            }
            let _ = request.respond(response);
        }
        Err(_) => {
            let _ = request.respond(Response::from_string("Not Found").with_status_code(404));
        }
    }
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "application/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("json") => "application/json; charset=utf-8",
        Some("png") => "image/png",
        Some("ico") => "image/x-icon",
        _ => "application/octet-stream",
    }
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}
