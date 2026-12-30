import type { MineMap, PitLayer, UnitMode, UnitPosition } from '../../models/pit.model';

export interface PitPalette {
  background: string;
  intersection: string;
  switchback: string;
  layers: Record<PitLayer, string>;
  modes: Record<UnitMode, string>;
}

export interface ViewportTransform {
  minX: number;
  minY: number;
  scale: number;
  offsetX: number;
  offsetY: number;
  height: number;
}

const LAYER_ORDER: readonly PitLayer[] = [
  'safety_berm',
  'bench_road',
  'haul_ramp',
  'switchback',
  'loading_bay',
  'dump_pocket',
];

const LAYER_WIDTH: Record<PitLayer, number> = {
  safety_berm: 1.5,
  bench_road: 4,
  haul_ramp: 5.5,
  switchback: 6,
  loading_bay: 7,
  dump_pocket: 7,
};

const MODE_RADIUS: Record<UnitMode, number> = {
  haul_truck: 5.5,
  water_truck: 4.5,
  grader: 4.2,
  light_vehicle: 3.2,
};

export function computeTransform(
  mineMap: MineMap,
  width: number,
  height: number,
  padding = 28,
): ViewportTransform {
  let minX = Number.POSITIVE_INFINITY;
  let minY = Number.POSITIVE_INFINITY;
  let maxX = Number.NEGATIVE_INFINITY;
  let maxY = Number.NEGATIVE_INFINITY;

  for (const node of mineMap.nodes) {
    if (node.x < minX) minX = node.x;
    if (node.y < minY) minY = node.y;
    if (node.x > maxX) maxX = node.x;
    if (node.y > maxY) maxY = node.y;
  }

  if (!Number.isFinite(minX)) {
    return { minX: 0, minY: 0, scale: 1, offsetX: padding, offsetY: padding, height };
  }

  const spanX = Math.max(maxX - minX, 1);
  const spanY = Math.max(maxY - minY, 1);
  const usableW = Math.max(width - padding * 2, 1);
  const usableH = Math.max(height - padding * 2, 1);
  const scale = Math.min(usableW / spanX, usableH / spanY);
  const offsetX = (width - spanX * scale) / 2;
  const offsetY = (height - spanY * scale) / 2;

  return { minX, minY, scale, offsetX, offsetY, height };
}

export function projectPoint(
  transform: ViewportTransform,
  worldX: number,
  worldY: number,
): [number, number] {
  const screenX = transform.offsetX + (worldX - transform.minX) * transform.scale;
  const screenY =
    transform.height - (transform.offsetY + (worldY - transform.minY) * transform.scale);
  return [screenX, screenY];
}

export function readPalette(element: Element): PitPalette {
  const styles = getComputedStyle(element);
  const token = (name: string, fallback: string) =>
    styles.getPropertyValue(name).trim() || fallback;
  return {
    background: token('--hts-map-bg', '#171411'),
    intersection: token('--hts-map-intersection', '#e59a1a'),
    switchback: token('--hts-map-switchback', '#e05a3a'),
    layers: {
      haul_ramp: token('--hts-layer-haul-ramp', '#8c6d4f'),
      bench_road: token('--hts-layer-bench-road', '#6d665c'),
      switchback: token('--hts-layer-switchback', '#d97736'),
      safety_berm: token('--hts-layer-safety-berm', '#4a4239'),
      loading_bay: token('--hts-layer-loading-bay', '#2ca58d'),
      dump_pocket: token('--hts-layer-dump-pocket', '#d94e4e'),
    },
    modes: {
      haul_truck: token('--hts-mode-haul-truck', '#f2a900'),
      light_vehicle: token('--hts-mode-light-vehicle', '#57b8ff'),
      grader: token('--hts-mode-grader', '#9be564'),
      water_truck: token('--hts-mode-water-truck', '#4adede'),
    },
  };
}

export function drawPit(
  ctx: CanvasRenderingContext2D,
  width: number,
  height: number,
  mineMap: MineMap | null,
  units: readonly UnitPosition[],
  palette: PitPalette,
): void {
  ctx.fillStyle = palette.background;
  ctx.fillRect(0, 0, width, height);
  if (mineMap === null) return;

  const transform = computeTransform(mineMap, width, height);
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';

  for (const layer of LAYER_ORDER) {
    ctx.strokeStyle = palette.layers[layer];
    ctx.lineWidth = LAYER_WIDTH[layer];
    for (const edge of mineMap.edges) {
      if (edge.layer !== layer || edge.shape.length < 2) continue;
      ctx.beginPath();
      const [startX, startY] = projectPoint(transform, edge.shape[0]![0], edge.shape[0]![1]);
      ctx.moveTo(startX, startY);
      for (const point of edge.shape.slice(1)) {
        const [nextX, nextY] = projectPoint(transform, point[0], point[1]);
        ctx.lineTo(nextX, nextY);
      }
      ctx.stroke();
    }
  }

  for (const node of mineMap.nodes) {
    if (!node.intersection && !node.switchback) continue;
    const [nodeX, nodeY] = projectPoint(transform, node.x, node.y);
    ctx.fillStyle = node.switchback ? palette.switchback : palette.intersection;
    ctx.beginPath();
    ctx.arc(nodeX, nodeY, node.switchback ? 4.5 : 3.5, 0, Math.PI * 2);
    ctx.fill();
  }

  for (const unit of units) {
    const [unitX, unitY] = projectPoint(transform, unit.x, unit.y);
    ctx.fillStyle = palette.modes[unit.mode];
    ctx.beginPath();
    ctx.arc(unitX, unitY, MODE_RADIUS[unit.mode], 0, Math.PI * 2);
    ctx.fill();
  }
}
