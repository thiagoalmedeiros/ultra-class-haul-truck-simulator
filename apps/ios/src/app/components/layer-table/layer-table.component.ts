import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { PIT_LAYERS, type MineEdge, type PitLayer } from '../../models/pit.model';

interface LayerRow {
  layer: PitLayer;
  label: string;
  count: number;
  lengthM: number;
  maxGradePct: number;
}

const LAYER_LABELS: Record<PitLayer, string> = {
  haul_ramp: 'Haul ramps',
  bench_road: 'Bench roads',
  switchback: 'Switchbacks',
  safety_berm: 'Safety berms',
  loading_bay: 'Shovel loading bays',
  dump_pocket: 'Crusher & dump pockets',
};

@Component({
  selector: 'hts-layer-table',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './layer-table.component.html',
  styleUrl: './layer-table.component.css',
})
export class LayerTableComponent {
  readonly edges = input<readonly MineEdge[]>([]);

  protected readonly rows = computed<LayerRow[]>(() => {
    const allEdges = this.edges();
    return PIT_LAYERS.map((layer) => {
      const matching = allEdges.filter((edge) => edge.layer === layer);
      const lengthM = matching.reduce((sum, edge) => sum + edge.lengthM, 0);
      const maxGradePct = matching.reduce(
        (peak, edge) => Math.max(peak, Math.abs(edge.gradePct)),
        0,
      );
      return {
        layer,
        label: LAYER_LABELS[layer],
        count: matching.length,
        lengthM: Math.round(lengthM),
        maxGradePct: Math.round(maxGradePct * 10) / 10,
      };
    });
  });
}
