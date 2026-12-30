import { ChangeDetectionStrategy, Component } from '@angular/core';
import { NetworkReportContainer } from '../../containers/network-report/network-report.container';

@Component({
  selector: 'hts-network-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [NetworkReportContainer],
  templateUrl: './network.page.html',
  styleUrl: './network.page.css',
})
export class NetworkPage {}
