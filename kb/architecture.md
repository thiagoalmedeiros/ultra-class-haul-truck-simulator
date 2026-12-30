# Architecture

Ultra-Class Haul Truck Simulator is built from modular, reusable Rust crates and an Angular/TypeScript Instructor Operating Station connected over typed HTTP/JSON APIs.

## Building blocks

| Folder | Role |
|---|---|
| `libs/` | Standalone reusable libraries (`mine_terrain` in Rust, `@hts/guardrails` in TypeScript). |
| `services/` | Runnable Rust backend services (`sim`) that compose `libs/` crates and expose local HTTP/JSON APIs. |
| `apps/` | User-facing Angular/TypeScript applications (`@hts/ios`) that talk to services over versioned HTTP contracts. |
| `infra/` | Containerization, local deployment definitions, and root wiring checks. |
| `kb/` | Project knowledge base: architecture and open-pit mining operations standards. |

## Parts

- **`libs/mine-terrain`** (`mine_terrain` Rust crate) — Zero-dependency mine-plan and digital elevation model (DEM) XML parser that converts survey contours and pit geometry into a shared meter-based 3D terrain mesh and haul-road network (`mine-map/1`) with benches, switchbacks, ramp grades, safety berms, shovel loading bays, crusher dump pockets, and right-of-way intersections.
- **`libs/guardrails`** (`@hts/guardrails` TypeScript library) — Provides shared repository guardrail checks for TypeScript/Angular codebases.
- **`services/sim`** (`sim` Rust crate) — Composes `mine_terrain` to run a deterministic fixed-timestep (10 Hz) multi-unit open-pit fleet simulation in SQLite and serve the HTTP API and built Angular Instructor Operating Station.
- **`apps/ios`** (`@hts/ios` Angular/TypeScript app) — Instructor Operating Station displaying the live pit map, haul-road and terrain report, and simulator roadmap catalog over the sim HTTP API.
- **`infra/`** — Multi-stage Dockerfile, Docker Compose configuration, and `infra:check` root wiring and `#`-comment verification.

## How the blocks connect

```text
+------------------------------------------------------------------+
|                ULTRA-CLASS HAUL TRUCK SIMULATOR                  |
|                                                                  |
|  +------------------------------------------------------------+  |
|  | apps/ios     Instructor Operating Station (Angular / TS)   |  |
|  +-----------------------------^------------------------------+  |
|                                | HTTP / JSON                     |
|  +-----------------------------+------------------------------+  |
|  | services/sim Deterministic Fleet Simulation (Rust + SQLite)|  |
|  +-----------------------------^------------------------------+  |
|                                | Cargo path dependency           |
|  +-----------------------------+------------------------------+  |
|  | libs/*       mine_terrain (Rust), @hts/guardrails (TS)     |  |
|  +-----------------------------^------------------------------+  |
|                                |                                 |
|  +-----------------------------+------------------------------+  |
|  | infra/       Containerization (Docker, Compose)            |  |
|  +------------------------------------------------------------+  |
+------------------------------------------------------------------+
```

Root `Taskfile.yml` delegates to each part's `Taskfile.yml` (`install`, `build`, `test`, `format`, `check`, `guardrails`, `clean`), where each part runs its own local guardrails during `task guardrails` and `task check`.
