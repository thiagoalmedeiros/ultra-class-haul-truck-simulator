# Open-Pit Mining Operations Reference

This reference captures the physical and procedural conventions modeled by the `mine-map/1` terrain/haul-road graph and the deterministic fleet simulator.

## Open-Pit Geometry

- **Benches:** Terraced working levels cut at fixed vertical intervals (typically 12 m to 20 m). The synthetic reference pit spans four benches from the 1,200 m rim down to the 1,120 m pit floor.
- **Haul Ramps:** Primary inclined haulage ways connecting benches. Standard ultra-class haul ramps target 8% to 10% grade, with wider running widths (30 m to 36 m, at least 3.5x the ~9.5 m overall width of a 400-ton truck) to permit two-way passing.
- **Switchbacks:** Hairpin turns reversing ramp direction on steep pit walls, with flattened grade transitions (<= 4%) and extra turning radius for rigid-frame 400-ton chassis geometry.
- **Safety Berms:** Continuous compacted rock windrows along the drop-off edge of every elevated ramp, bench road, and dump point. Standard minimum height is at least half the rolling radius (roughly >= 2.0 m for 59/80R63 4 m OTR tires).

## Operational Zones

- **Shovel Loading Bays:** Wide pit-floor or lower-bench pads where hydraulic/cable shovels load haul trucks in multi-pass bucket cycles (nominal 400 metric ton payload).
- **Crusher Dump Pockets:** Rim-level primary gyratory crusher bays and waste-rock dump points equipped with tie-down berms and controlled backing approaches.

## Fleet Right-of-Way Hierarchy

Standard open-pit right-of-way precedence used at haul-road intersections:

1. **Loaded Ultra-Class Haul Trucks** (`haul_truck` carrying payload, especially ascending or descending primary ramps).
2. **Empty Ultra-Class Haul Trucks** returning to shovel loading bays.
3. **Heavy Support Equipment** (`grader`, `water_truck`) maintaining road crowns and dust suppression.
4. **Light Vehicles** (`light_vehicle`) carrying supervisors or maintenance crews, which always yield to heavy haulage equipment.
