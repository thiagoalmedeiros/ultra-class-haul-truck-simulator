import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideRouter, Router } from '@angular/router';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { App } from './app';
import { routes } from './app.routes';
import type { MineMap, SimState, SimSummary } from './models/pit.model';

const SAMPLE_MAP: MineMap = {
  schema: 'mine-map/1',
  name: 'Copper Ridge Open-Pit',
  source: 'open_pit.mine.xml',
  nodes: [
    {
      id: 'shovel_1',
      x: 120,
      y: 160,
      z: 1120,
      intersection: true,
      switchback: false,
      shovelBay: true,
      crusherPocket: false,
      rightOfWay: 'bay_entry',
    },
    {
      id: 'switchback_west',
      x: 320,
      y: 260,
      z: 1160,
      intersection: false,
      switchback: true,
      shovelBay: false,
      crusherPocket: false,
      rightOfWay: 'haul_priority',
    },
    {
      id: 'crusher_1',
      x: 680,
      y: 440,
      z: 1204,
      intersection: false,
      switchback: false,
      shovelBay: false,
      crusherPocket: true,
      rightOfWay: 'bay_entry',
    },
  ],
  edges: [
    {
      id: 's1:0',
      layer: 'haul_ramp',
      from: 'shovel_1',
      to: 'switchback_west',
      shape: [
        [120, 160, 1120],
        [320, 260, 1160],
      ],
      lengthM: 224,
      gradePct: 8,
      bermHeightM: 2.2,
      name: 'West Ramp',
    },
    {
      id: 's2:0',
      layer: 'dump_pocket',
      from: 'switchback_west',
      to: 'crusher_1',
      shape: [
        [320, 260, 1160],
        [680, 440, 1204],
      ],
      lengthM: 404,
      gradePct: 7.5,
      bermHeightM: 2.5,
      name: 'Primary Crusher',
    },
  ],
};

const SAMPLE_STATE: SimState = {
  tick: 42,
  units: [
    {
      id: 1,
      mode: 'haul_truck',
      x: 220,
      y: 210,
      z: 1140,
      speedMps: 6.2,
      payloadT: 400,
      loaded: true,
    },
  ],
};

const SAMPLE_SUMMARY: SimSummary = {
  tick: 42,
  simTimeS: 4.2,
  units: { haulTruck: 12, lightVehicle: 8, grader: 2, waterTruck: 2 },
  cycles: { haulTruck: 3, lightVehicle: 5, grader: 1, waterTruck: 2 },
  frames: 1008,
  intersections: 5,
  elevationRangeM: [1120, 1204],
  database: { location: ':memory:', nodes: 17, edges: 32, frames: 1008 },
};

describe('App', () => {
  beforeEach(async () => {
    vi.useFakeTimers();
    await TestBed.configureTestingModule({
      imports: [App],
      providers: [provideRouter(routes), provideHttpClient(), provideHttpClientTesting()],
    }).compileComponents();
  });

  afterEach(() => {
    vi.useRealTimers();
    TestBed.resetTestingModule();
  });

  it('renders live pit, haul network, and platform routes with live telemetry', async () => {
    const fixture = TestBed.createComponent(App);
    const router = TestBed.inject(Router);
    const httpMock = TestBed.inject(HttpTestingController);

    await router.navigateByUrl('/');
    fixture.detectChanges();

    httpMock.expectOne('/api/map').flush(SAMPLE_MAP);
    httpMock.expectOne('/api/state').flush(SAMPLE_STATE);
    httpMock.expectOne('/api/summary').flush(SAMPLE_SUMMARY);
    fixture.detectChanges();

    const hostElement = fixture.nativeElement as HTMLElement;
    expect(hostElement.textContent).toContain('Copper Ridge Open-Pit');
    expect(hostElement.textContent).toContain('Live · 10 Hz');
    expect(hostElement.textContent).toContain('4.2 s');

    await router.navigateByUrl('/network');
    fixture.detectChanges();
    expect(hostElement.textContent).toContain('Haul ramps');
    expect(hostElement.textContent).toContain('shovel_1');
    expect(hostElement.textContent).toContain('switchback_west');

    await router.navigateByUrl('/platform');
    fixture.detectChanges();
    expect(hostElement.textContent).toContain('Open-pit terrain & haul-road graph');
    expect(hostElement.textContent).toContain('Diesel-electric powertrain & dynamic retarder');

    httpMock.verify();
  });
});
