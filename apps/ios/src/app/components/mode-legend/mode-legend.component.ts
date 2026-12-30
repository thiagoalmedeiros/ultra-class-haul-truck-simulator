import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { UNIT_MODES, unitCountFor, type UnitCounts, type UnitMode } from '../../models/pit.model';

interface LegendRow {
  mode: UnitMode;
  label: string;
  cssClass: string;
  active: number;
  cycles: number;
}

const MODE_LABELS: Record<UnitMode, { label: string; cssClass: string }> = {
  haul_truck: { label: 'Ultra-class haul trucks', cssClass: 'haul-truck' },
  light_vehicle: { label: 'Light vehicles', cssClass: 'light-vehicle' },
  grader: { label: 'Motor graders', cssClass: 'grader' },
  water_truck: { label: 'Water trucks', cssClass: 'water-truck' },
};

@Component({
  selector: 'hts-mode-legend',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './mode-legend.component.html',
  styleUrl: './mode-legend.component.css',
})
export class ModeLegendComponent {
  readonly units = input<UnitCounts | null>(null);
  readonly cycles = input<UnitCounts | null>(null);

  protected readonly rows = computed<LegendRow[]>(() => {
    const unitCounts = this.units();
    const cycleCounts = this.cycles();
    return UNIT_MODES.map((mode) => ({
      mode,
      label: MODE_LABELS[mode].label,
      cssClass: MODE_LABELS[mode].cssClass,
      active: unitCounts ? unitCountFor(unitCounts, mode) : 0,
      cycles: cycleCounts ? unitCountFor(cycleCounts, mode) : 0,
    }));
  });
}
