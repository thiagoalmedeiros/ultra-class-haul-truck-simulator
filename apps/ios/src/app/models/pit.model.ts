export type UnitMode = 'haul_truck' | 'light_vehicle' | 'grader' | 'water_truck';
export type PitLayer =
  'haul_ramp' | 'bench_road' | 'switchback' | 'safety_berm' | 'loading_bay' | 'dump_pocket';
export type ConnectionStatus = 'connecting' | 'live' | 'offline';

export const UNIT_MODES: readonly UnitMode[] = [
  'haul_truck',
  'light_vehicle',
  'grader',
  'water_truck',
];

export const PIT_LAYERS: readonly PitLayer[] = [
  'haul_ramp',
  'bench_road',
  'switchback',
  'safety_berm',
  'loading_bay',
  'dump_pocket',
];

export interface MineNode {
  id: string;
  x: number;
  y: number;
  z: number;
  intersection: boolean;
  switchback: boolean;
  shovelBay: boolean;
  crusherPocket: boolean;
  rightOfWay: string;
}

export interface MineEdge {
  id: string;
  layer: PitLayer;
  from: string;
  to: string;
  shape: [number, number, number][];
  lengthM: number;
  gradePct: number;
  bermHeightM: number;
  name: string | null;
}

export interface MineMap {
  schema: 'mine-map/1';
  name: string;
  source: string;
  nodes: MineNode[];
  edges: MineEdge[];
}

export interface UnitPosition {
  id: number;
  mode: UnitMode;
  x: number;
  y: number;
  z: number;
  speedMps: number;
  payloadT: number;
  loaded: boolean;
}

export interface SimState {
  tick: number;
  units: UnitPosition[];
}

export interface UnitCounts {
  haulTruck: number;
  lightVehicle: number;
  grader: number;
  waterTruck: number;
}

export interface SimSummary {
  tick: number;
  simTimeS: number;
  units: UnitCounts;
  cycles: UnitCounts;
  frames: number;
  intersections: number;
  elevationRangeM: [number, number];
  database: { location: string; nodes: number; edges: number; frames: number };
}

export function unitCountFor(counts: UnitCounts, mode: UnitMode): number {
  switch (mode) {
    case 'haul_truck':
      return counts.haulTruck;
    case 'light_vehicle':
      return counts.lightVehicle;
    case 'grader':
      return counts.grader;
    case 'water_truck':
      return counts.waterTruck;
  }
}
