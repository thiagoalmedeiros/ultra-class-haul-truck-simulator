import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KpiCardComponent } from '../../components/kpi-card/kpi-card.component';
import { LayerTableComponent } from '../../components/layer-table/layer-table.component';
import { NodeTableComponent } from '../../components/node-table/node-table.component';
import { SimApiService } from '../../services/sim-api.service';

@Component({
  selector: 'hts-network-report',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KpiCardComponent, LayerTableComponent, NodeTableComponent],
  templateUrl: './network-report.container.html',
  styleUrl: './network-report.container.css',
})
export class NetworkReportContainer {
  protected readonly api = inject(SimApiService);

  protected readonly nodeCount = computed(() => String(this.api.map()?.nodes.length ?? 0));
  protected readonly edgeCount = computed(() => String(this.api.map()?.edges.length ?? 0));
  protected readonly switchbackCount = computed(() =>
    String(this.api.map()?.nodes.filter((node) => node.switchback).length ?? 0),
  );
  protected readonly bayCount = computed(() => {
    const nodes = this.api.map()?.nodes ?? [];
    const bays = nodes.filter((node) => node.shovelBay || node.crusherPocket).length;
    return String(bays);
  });
}
