import { Injectable, signal } from '@angular/core';
import type { PlatformModule } from '../models/platform.model';

const CATALOGUE: PlatformModule[] = [
  {
    id: 'mine-terrain',
    layer: 'pit-world',
    name: 'Open-pit terrain & haul-road graph',
    status: 'live',
    milestones: ['T01'],
    summary:
      'Zero-dep mine-plan XML & DEM parser building a 3D terrain mesh and haul-road graph with grades, berms, switchbacks, and bays.',
  },
  {
    id: 'sim-core',
    layer: 'pit-world',
    name: 'Deterministic simulation runner',
    status: 'live',
    milestones: ['T00'],
    summary:
      'Fixed-timestep 10 Hz open-pit simulation engine with SQLite telemetry and repeatable SHA-256 state hashes.',
  },
  {
    id: 'vehicle-physics',
    layer: 'vehicle-dynamics',
    name: 'Rigid-body chassis, suspension & tire physics',
    status: 'planned',
    milestones: ['M1', 'M2'],
    summary:
      '6-DOF ultra-class 400-ton haul truck dynamics with hydro-pneumatic struts, load-transfer weight shifts, and Pacejka tire curves.',
  },
  {
    id: 'powertrain-retarder',
    layer: 'vehicle-dynamics',
    name: 'Diesel-electric powertrain & dynamic retarder',
    status: 'planned',
    milestones: ['M3', 'M4'],
    summary:
      'Alternator, traction motors, retarding grid thermal envelope, rimpull curves, and service/emergency wet-disc brake fade.',
  },
  {
    id: 'hydraulic-hoist',
    layer: 'vehicle-dynamics',
    name: 'Hydraulic dump hoist & payload CoG shift',
    status: 'planned',
    milestones: ['M5'],
    summary:
      'Two-stage dump cylinders, dynamic center-of-gravity shift, and tailgate interlocks at crusher and waste dumps.',
  },
  {
    id: 'cab-gauges',
    layer: 'cab-systems',
    name: 'Operator cab, mirrors, cameras & VIMS gauges',
    status: 'planned',
    milestones: ['M6', 'M7'],
    summary:
      'High-mount cab viewpoint, multi-view blind-spot cameras, payload/strut telemetry, and annunciator alarm panel.',
  },
  {
    id: 'proximity-awareness',
    layer: 'cab-systems',
    name: 'Proximity awareness & blind-spot detection',
    status: 'planned',
    milestones: ['M8'],
    summary:
      '360-degree radar and transponder zones alerting operators to light vehicles, personnel, and berms.',
  },
  {
    id: 'pit-traffic-dispatch',
    layer: 'pit-operations',
    name: 'Shovel spotting, crusher dumping & pit traffic',
    status: 'planned',
    milestones: ['M9', 'M10'],
    summary:
      'Coordinated haul fleet traffic, right-of-way enforcement, excavator spotting, and dispatch cycle timing.',
  },
  {
    id: 'weather-surface',
    layer: 'pit-operations',
    name: 'Dynamic road friction, dust & visibility',
    status: 'planned',
    milestones: ['M11', 'M12'],
    summary:
      'Dry, wet, muddy, and icy haul-road traction, fugitive dust plumes, rain, fog, and night-shift lighting.',
  },
  {
    id: 'fault-injection',
    layer: 'instructor-station',
    name: 'Instructor fault injection & emergency drills',
    status: 'planned',
    milestones: ['M13', 'M14'],
    summary:
      'Live injection of retarder overtemp, tire blowout, steering loss, and engine fire suppression drills.',
  },
  {
    id: 'debrief-scoring',
    layer: 'instructor-station',
    name: 'Deterministic replay, telemetry & competency scoring',
    status: 'planned',
    milestones: ['M15', 'M16'],
    summary:
      'Timeline scrubbing, safety-violation scoring, fuel/cycle KPIs, and trainee debrief report export.',
  },
  {
    id: 'soak-verification',
    layer: 'verification',
    name: 'Shift soak tests & Playwright E2E suite',
    status: 'planned',
    milestones: ['M17', 'M18'],
    summary:
      'Multi-hour CPU determinism soak benchmarks, end-to-end IOS browser checks, and release readiness checks.',
  },
];

@Injectable({ providedIn: 'root' })
export class PlatformCatalogService {
  readonly modules = signal<readonly PlatformModule[]>(CATALOGUE).asReadonly();
}
