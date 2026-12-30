import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { MineMap, SimState, SimSummary } from '../models/pit.model';
import { SimApiService } from './sim-api.service';

const MAP: MineMap = {
  schema: 'mine-map/1',
  name: 'Copper Ridge Open-Pit',
  source: 'open_pit.mine.xml',
  nodes: [],
  edges: [],
};

const STATE: SimState = {
  tick: 12,
  units: [
    {
      id: 1,
      mode: 'haul_truck',
      x: 100,
      y: 200,
      z: 1180,
      speedMps: 8.5,
      payloadT: 400,
      loaded: true,
    },
  ],
};

const SUMMARY: SimSummary = {
  tick: 12,
  simTimeS: 1.2,
  units: { haulTruck: 12, lightVehicle: 8, grader: 2, waterTruck: 2 },
  cycles: { haulTruck: 1, lightVehicle: 2, grader: 0, waterTruck: 1 },
  frames: 288,
  intersections: 5,
  elevationRangeM: [1120, 1204],
  database: { location: ':memory:', nodes: 17, edges: 32, frames: 288 },
};

describe('SimApiService', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting()],
    });
  });

  afterEach(() => {
    vi.useRealTimers();
    TestBed.resetTestingModule();
  });

  it('loads map, state, and summary and transitions to live status', () => {
    const service = TestBed.inject(SimApiService);
    const httpMock = TestBed.inject(HttpTestingController);

    expect(service.status()).toBe('connecting');

    httpMock.expectOne('/api/map').flush(MAP);
    httpMock.expectOne('/api/state').flush(STATE);
    httpMock.expectOne('/api/summary').flush(SUMMARY);

    expect(service.status()).toBe('live');
    expect(service.map()?.name).toBe('Copper Ridge Open-Pit');
    expect(service.state()?.tick).toBe(12);
    expect(service.summary()?.intersections).toBe(5);

    vi.advanceTimersByTime(100);
    httpMock.expectOne('/api/state').flush({ tick: 13, units: [] });
    expect(service.state()?.tick).toBe(13);

    httpMock.verify();
  });

  it('marks status offline when map or polling requests fail and retries on summary tick', () => {
    const service = TestBed.inject(SimApiService);
    const httpMock = TestBed.inject(HttpTestingController);

    httpMock.expectOne('/api/map').flush('err', { status: 503, statusText: 'Unavailable' });
    httpMock.expectOne('/api/state').flush('err', { status: 503, statusText: 'Unavailable' });
    httpMock.expectOne('/api/summary').flush('err', { status: 503, statusText: 'Unavailable' });
    expect(service.status()).toBe('offline');

    vi.advanceTimersByTime(1000);
    const mapReq = httpMock.expectOne('/api/map');
    mapReq.flush(MAP);
    const stateReqs = httpMock.match('/api/state');
    for (const req of stateReqs) req.flush(STATE);
    httpMock.expectOne('/api/summary').flush(SUMMARY);

    expect(service.status()).toBe('live');
    httpMock.verify();
  });
});
