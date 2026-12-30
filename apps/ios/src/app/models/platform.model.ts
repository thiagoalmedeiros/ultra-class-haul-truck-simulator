export type PlatformLayer =
  | 'pit-world'
  | 'vehicle-dynamics'
  | 'cab-systems'
  | 'pit-operations'
  | 'instructor-station'
  | 'verification';

export type ModuleStatus = 'live' | 'in-progress' | 'planned';

export interface PlatformModule {
  id: string;
  layer: PlatformLayer;
  name: string;
  summary: string;
  status: ModuleStatus;
  milestones: string[];
}

export const LAYER_ORDER: readonly { id: PlatformLayer; label: string }[] = [
  { id: 'pit-world', label: 'Open-pit world' },
  { id: 'vehicle-dynamics', label: 'Vehicle dynamics' },
  { id: 'cab-systems', label: 'Cab & operator systems' },
  { id: 'pit-operations', label: 'Pit operations & safety' },
  { id: 'instructor-station', label: 'Instructor operating station' },
  { id: 'verification', label: 'Verification & certification' },
];
