import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import type { PlatformModule } from '../../models/platform.model';

@Component({
  selector: 'hts-module-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './module-card.component.html',
  styleUrl: './module-card.component.css',
})
export class ModuleCardComponent {
  readonly module = input.required<PlatformModule>();
}
