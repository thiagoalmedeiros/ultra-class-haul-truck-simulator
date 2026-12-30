import { ChangeDetectionStrategy, Component } from '@angular/core';
import { LiveOverviewContainer } from '../../containers/live-overview/live-overview.container';

@Component({
  selector: 'hts-live-pit-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [LiveOverviewContainer],
  templateUrl: './live-pit.page.html',
  styleUrl: './live-pit.page.css',
})
export class LivePitPage {}
