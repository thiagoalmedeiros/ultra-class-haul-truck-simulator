# Ultra-Class Haul Truck Simulator

A deterministic 400-ton open-pit haul truck training simulator built around three core components:

- **Mine Terrain & Haul-Road Network (`libs/mine-terrain`)**: Shared 3D open-pit mine terrain and haul-road graph (`mine-map/1`).
- **Simulation Runner (`services/sim`)**: Fixed-timestep Rust simulation engine backed by SQLite.
- **Instructor Operating Station (`apps/ios`)**: Angular and TypeScript console for monitoring and controlling training sessions.
