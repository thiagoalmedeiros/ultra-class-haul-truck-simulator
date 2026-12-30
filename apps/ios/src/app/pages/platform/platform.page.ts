import { ChangeDetectionStrategy, Component } from '@angular/core';
import { PlatformOverviewContainer } from '../../containers/platform-overview/platform-overview.container';

@Component({
  selector: 'hts-platform-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [PlatformOverviewContainer],
  templateUrl: './platform.page.html',
  styleUrl: './platform.page.css',
})
export class PlatformPage {}
