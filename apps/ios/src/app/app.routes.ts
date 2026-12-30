import type { Routes } from '@angular/router';

export const routes: Routes = [
  {
    path: '',
    title: 'Live pit · Ultra-Class Haul Truck Simulator',
    data: { heading: 'Live pit', subtitle: 'Open-pit mine operations, updated ten times a second' },
    loadComponent: () =>
      import('./pages/live-pit/live-pit.page').then((module) => module.LivePitPage),
  },
  {
    path: 'network',
    title: 'Haul network · Ultra-Class Haul Truck Simulator',
    data: { heading: 'Haul network', subtitle: 'Benches, ramps, switchbacks, berms, and bays' },
    loadComponent: () =>
      import('./pages/network/network.page').then((module) => module.NetworkPage),
  },
  {
    path: 'platform',
    title: 'Platform · Ultra-Class Haul Truck Simulator',
    data: {
      heading: 'Platform',
      subtitle: 'Simulator roadmap modules from foundation to full operator certification',
    },
    loadComponent: () =>
      import('./pages/platform/platform.page').then((module) => module.PlatformPage),
  },
  { path: '**', redirectTo: '' },
];
