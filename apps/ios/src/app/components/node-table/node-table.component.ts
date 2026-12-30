import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import type { MineNode } from '../../models/pit.model';

interface NodeRow {
  id: string;
  coords: string;
  elevationM: number;
  role: string;
  rightOfWay: string;
}

@Component({
  selector: 'hts-node-table',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './node-table.component.html',
  styleUrl: './node-table.component.css',
})
export class NodeTableComponent {
  readonly nodes = input<readonly MineNode[]>([]);

  protected readonly rows = computed<NodeRow[]>(() =>
    this.nodes()
      .filter(
        (node) => node.intersection || node.switchback || node.shovelBay || node.crusherPocket,
      )
      .map((node) => ({
        id: node.id,
        coords: `${Math.round(node.x)}, ${Math.round(node.y)}`,
        elevationM: Math.round(node.z),
        role: describeRole(node),
        rightOfWay: node.rightOfWay.replaceAll('_', ' '),
      })),
  );
}

function describeRole(node: MineNode): string {
  const roles: string[] = [];
  if (node.shovelBay) roles.push('Shovel bay');
  if (node.crusherPocket) roles.push('Dump pocket');
  if (node.switchback) roles.push('Switchback');
  if (node.intersection) roles.push('Intersection');
  return roles.join(' · ');
}
