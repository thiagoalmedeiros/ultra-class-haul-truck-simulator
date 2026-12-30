# Ultra-Class Haul Truck Simulator

A deterministic 400-ton open-pit haul truck training simulator built on a shared 3D open-pit mine terrain and haul-road network (`mine-map/1`), a fixed-timestep Rust simulation runner (`services/sim`) backed by SQLite, and an Angular/TypeScript Instructor Operating Station (`apps/ios`).

## Run the demo

Needs Rust (`cargo`, `rustc`, `clippy`, `rustfmt`), Node 22, and [Task](https://taskfile.dev).

```sh
task demo
```

Then open http://localhost:8080.

## Headless verification

```sh
task sample
task sim:demo:headless
```

## Definition of Done

- Remove any temporary `plans/` directory after completing an implementation.
- Achieve a green execution of `task dod` (verifies `plans/` is removed, then runs `clean`, `guardrails`, `check`, and `test`).

More in [kb/](kb/index.md).
