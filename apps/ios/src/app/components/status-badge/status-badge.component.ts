import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import type { ConnectionStatus } from '../../models/pit.model';

const LABELS: Record<ConnectionStatus, string> = {
  connecting: 'Connecting to simulator',
  live: 'Live · 10 Hz',
  offline: 'Simulator offline',
};

@Component({
  selector: 'hts-status-badge',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './status-badge.component.html',
  styleUrl: './status-badge.component.css',
})
export class StatusBadgeComponent {
  readonly status = input.required<ConnectionStatus>();
  protected readonly label = computed(() => LABELS[this.status()]);
}
