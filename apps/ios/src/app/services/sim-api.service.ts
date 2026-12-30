import { HttpClient } from '@angular/common/http';
import { DestroyRef, Injectable, inject, signal, type WritableSignal } from '@angular/core';
import type { ConnectionStatus, MineMap, SimState, SimSummary } from '../models/pit.model';

const STATE_EVERY_MS = 100;
const SUMMARY_EVERY_MS = 1000;

@Injectable({ providedIn: 'root' })
export class SimApiService {
  private readonly http = inject(HttpClient);

  private readonly mapSignal = signal<MineMap | null>(null);
  private readonly stateSignal = signal<SimState | null>(null);
  private readonly summarySignal = signal<SimSummary | null>(null);
  private readonly statusSignal = signal<ConnectionStatus>('connecting');

  readonly map = this.mapSignal.asReadonly();
  readonly state = this.stateSignal.asReadonly();
  readonly summary = this.summarySignal.asReadonly();
  readonly status = this.statusSignal.asReadonly();

  private mapLoading = false;

  constructor() {
    const destroyRef = inject(DestroyRef);
    this.loadMap();
    const stopState = this.poll('/api/state', this.stateSignal, STATE_EVERY_MS);
    const stopSummary = this.poll('/api/summary', this.summarySignal, SUMMARY_EVERY_MS, () =>
      this.loadMap(),
    );
    destroyRef.onDestroy(() => {
      stopState();
      stopSummary();
    });
  }

  private loadMap(): void {
    if (this.mapSignal() !== null || this.mapLoading) return;
    this.mapLoading = true;
    this.http.get<MineMap>('/api/map').subscribe({
      next: (mineMap) => {
        this.mapLoading = false;
        this.mapSignal.set(mineMap);
        this.statusSignal.set('live');
      },
      error: () => {
        this.mapLoading = false;
        this.statusSignal.set('offline');
      },
    });
  }

  private poll<TValue>(
    url: string,
    target: WritableSignal<TValue | null>,
    everyMs: number,
    onTick?: () => void,
  ): () => void {
    let busy = false;
    const run = () => {
      onTick?.();
      if (busy) return;
      busy = true;
      this.http.get<TValue>(url).subscribe({
        next: (value) => {
          busy = false;
          target.set(value);
          if (this.mapSignal() !== null) this.statusSignal.set('live');
        },
        error: () => {
          busy = false;
          this.statusSignal.set('offline');
        },
      });
    };
    run();
    const timer = setInterval(run, everyMs);
    return () => clearInterval(timer);
  }
}
