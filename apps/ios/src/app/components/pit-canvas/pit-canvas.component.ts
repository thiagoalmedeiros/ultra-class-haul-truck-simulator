import {
  ChangeDetectionStrategy,
  Component,
  effect,
  input,
  viewChild,
  type ElementRef,
} from '@angular/core';
import type { MineMap, UnitPosition } from '../../models/pit.model';
import { drawPit, readPalette } from './pit-render';

@Component({
  selector: 'hts-pit-canvas',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './pit-canvas.component.html',
  styleUrl: './pit-canvas.component.css',
})
export class PitCanvasComponent {
  readonly map = input<MineMap | null>(null);
  readonly units = input<readonly UnitPosition[]>([]);

  private readonly canvasRef = viewChild<ElementRef<HTMLCanvasElement>>('pitCanvas');

  constructor() {
    effect(() => {
      const element = this.canvasRef()?.nativeElement;
      if (!element) return;
      const ctx = element.getContext('2d');
      if (!ctx) return;
      const mineMap = this.map();
      const fleetUnits = this.units();
      drawPit(ctx, element.width, element.height, mineMap, fleetUnits, readPalette(element));
    });
  }
}
