import { describe, expect, it, vi } from 'vitest';
import type { MineMap, UnitPosition } from '../../models/pit.model';
import {
  computeTransform,
  drawPit,
  projectPoint,
  readPalette,
  type PitPalette,
} from './pit-render';

const SAMPLE_MAP: MineMap = {
  schema: 'mine-map/1',
  name: 'Copper Ridge',
  source: 'open_pit.mine.xml',
  nodes: [
    {
      id: 'n1',
      x: 0,
      y: 0,
      z: 1120,
      intersection: true,
      switchback: false,
      shovelBay: true,
      crusherPocket: false,
      rightOfWay: 'bay_entry',
    },
    {
      id: 'n2',
      x: 200,
      y: 100,
      z: 1200,
      intersection: false,
      switchback: true,
      shovelBay: false,
      crusherPocket: true,
      rightOfWay: 'haul_priority',
    },
  ],
  edges: [
    {
      id: 'e1',
      layer: 'haul_ramp',
      from: 'n1',
      to: 'n2',
      shape: [
        [0, 0, 1120],
        [200, 100, 1200],
      ],
      lengthM: 224,
      gradePct: 8,
      bermHeightM: 2.2,
      name: 'Main Ramp',
    },
  ],
};

const PALETTE: PitPalette = {
  background: '#171411',
  intersection: '#e59a1a',
  switchback: '#e05a3a',
  layers: {
    haul_ramp: '#8c6d4f',
    bench_road: '#6d665c',
    switchback: '#d97736',
    safety_berm: '#4a4239',
    loading_bay: '#2ca58d',
    dump_pocket: '#d94e4e',
  },
  modes: {
    haul_truck: '#f2a900',
    light_vehicle: '#57b8ff',
    grader: '#9be564',
    water_truck: '#4adede',
  },
};

function mockContext(): CanvasRenderingContext2D {
  return {
    fillStyle: '',
    strokeStyle: '',
    lineWidth: 1,
    lineCap: 'butt',
    lineJoin: 'miter',
    fillRect: vi.fn(),
    beginPath: vi.fn(),
    moveTo: vi.fn(),
    lineTo: vi.fn(),
    stroke: vi.fn(),
    arc: vi.fn(),
    fill: vi.fn(),
  } as unknown as CanvasRenderingContext2D;
}

describe('pit-render', () => {
  it('computes viewport transform and projects coordinates', () => {
    const transform = computeTransform(SAMPLE_MAP, 800, 400);
    const [originX, originY] = projectPoint(transform, 0, 0);
    const [topX, topY] = projectPoint(transform, 200, 100);
    expect(topX).toBeGreaterThan(originX);
    expect(topY).toBeLessThan(originY);

    const emptyTransform = computeTransform({ ...SAMPLE_MAP, nodes: [], edges: [] }, 800, 400);
    expect(emptyTransform.scale).toBe(1);
  });

  it('draws background, edges, intersections, switchbacks, and fleet units', () => {
    const ctx = mockContext();
    const units: UnitPosition[] = [
      {
        id: 1,
        mode: 'haul_truck',
        x: 100,
        y: 50,
        z: 1160,
        speedMps: 9.2,
        payloadT: 400,
        loaded: true,
      },
    ];
    drawPit(ctx, 800, 400, null, [], PALETTE);
    expect(ctx.fillRect).toHaveBeenCalledTimes(1);

    drawPit(ctx, 800, 400, SAMPLE_MAP, units, PALETTE);
    expect(ctx.stroke).toHaveBeenCalledTimes(1);
    expect(ctx.arc).toHaveBeenCalledTimes(3);
  });

  it('reads fallback palette values from an element without custom properties', () => {
    const div = document.createElement('div');
    const palette = readPalette(div);
    expect(palette.background).toBe('#171411');
    expect(palette.modes.haul_truck).toBe('#f2a900');
  });
});
