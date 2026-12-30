import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { HeroBannerComponent } from '../../components/hero-banner/hero-banner.component';
import { KpiCardComponent } from '../../components/kpi-card/kpi-card.component';
import { ModeLegendComponent } from '../../components/mode-legend/mode-legend.component';
import { PitCanvasComponent } from '../../components/pit-canvas/pit-canvas.component';
import { SimApiService } from '../../services/sim-api.service';

@Component({
  selector: 'hts-live-overview',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [HeroBannerComponent, KpiCardComponent, ModeLegendComponent, PitCanvasComponent],
  templateUrl: './live-overview.container.html',
  styleUrl: './live-overview.container.css',
})
export class LiveOverviewContainer {
  protected readonly api = inject(SimApiService);

  protected readonly pitTitle = computed(() => this.api.map()?.name ?? 'Copper Ridge Open-Pit');

  protected readonly simTimeLabel = computed(() => {
    const summary = this.api.summary();
    return summary ? `${summary.simTimeS.toFixed(1)} s` : '—';
  });

  protected readonly fleetTotal = computed(() => {
    const units = this.api.summary()?.units;
    if (!units) return '—';
    return String(units.haulTruck + units.lightVehicle + units.grader + units.waterTruck);
  });

  protected readonly elevationRange = computed(() => {
    const range = this.api.summary()?.elevationRangeM;
    return range ? `${Math.round(range[0])}–${Math.round(range[1])} m` : '—';
  });

  protected readonly frameCount = computed(() => {
    const summary = this.api.summary();
    return summary ? summary.frames.toLocaleString() : '—';
  });
}
