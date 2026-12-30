import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { ModuleCardComponent } from '../../components/module-card/module-card.component';
import { LAYER_ORDER, type PlatformModule } from '../../models/platform.model';
import { PlatformCatalogService } from '../../services/platform-catalog.service';

interface LayerGroup {
  id: string;
  label: string;
  modules: PlatformModule[];
}

@Component({
  selector: 'hts-platform-overview',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ModuleCardComponent],
  templateUrl: './platform-overview.container.html',
  styleUrl: './platform-overview.container.css',
})
export class PlatformOverviewContainer {
  private readonly catalog = inject(PlatformCatalogService);

  protected readonly groups = computed<LayerGroup[]>(() => {
    const allModules = this.catalog.modules();
    return LAYER_ORDER.map((layer) => ({
      id: layer.id,
      label: layer.label,
      modules: allModules.filter((item) => item.layer === layer.id),
    })).filter((group) => group.modules.length > 0);
  });
}
