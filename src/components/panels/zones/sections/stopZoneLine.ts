import type { StopZone } from "../../../../store";

export const STOP_ZONE_COORD_MIN = -99999;
export const STOP_ZONE_COORD_MAX = 99999;
export const STOP_ZONE_SIZE_MAX = 99999;

export interface StopZoneLine {
  x1: number;
  y1: number;
  x2: number;
  y2: number;
}

function clamp(value: number, min: number, max: number): number {
  const integer = Number.isFinite(value) ? Math.trunc(value) : min;
  return Math.min(max, Math.max(min, integer));
}

function clampCoord(value: number): number {
  return clamp(value, STOP_ZONE_COORD_MIN, STOP_ZONE_COORD_MAX);
}

/**
 * The editor shows a zone as a line between its top-left and bottom-right
 * corners. The stored rectangle is half-open internally, so the far endpoint
 * is `x + width - 1` (and likewise for y).
 */
export function zoneToLine(zone: StopZone): StopZoneLine {
  const x1 = clampCoord(zone.x);
  const y1 = clampCoord(zone.y);
  const width = Math.min(
    STOP_ZONE_SIZE_MAX,
    Math.max(1, Number.isFinite(zone.width) ? Math.trunc(zone.width) : 1),
  );
  const height = Math.min(
    STOP_ZONE_SIZE_MAX,
    Math.max(1, Number.isFinite(zone.height) ? Math.trunc(zone.height) : 1),
  );

  return {
    x1,
    y1,
    x2: clampCoord(x1 + width - 1),
    y2: clampCoord(y1 + height - 1),
  };
}

/** Rebuilds the stored rectangle from the two editor endpoints. */
export function lineToZone(
  line: StopZoneLine,
): Pick<StopZone, "x" | "y" | "width" | "height"> {
  const x1 = clampCoord(line.x1);
  const y1 = clampCoord(line.y1);
  const x2 = clampCoord(line.x2);
  const y2 = clampCoord(line.y2);

  return {
    x: Math.min(x1, x2),
    y: Math.min(y1, y2),
    width: Math.min(STOP_ZONE_SIZE_MAX, Math.abs(x2 - x1) + 1),
    height: Math.min(STOP_ZONE_SIZE_MAX, Math.abs(y2 - y1) + 1),
  };
}

/** Coordinates for a compact SVG line preview inside the editor row. */
export function linePreviewPoints(zone: StopZone) {
  const line = zoneToLine(zone);
  const viewWidth = 44;
  const viewHeight = 20;
  const padding = 3;

  const spanX = Math.abs(line.x2 - line.x1);
  const spanY = Math.abs(line.y2 - line.y1);
  const scale = Math.min(
    (viewWidth - padding * 2) / Math.max(spanX, 1),
    (viewHeight - padding * 2) / Math.max(spanY, 1),
  );

  const minX = Math.min(line.x1, line.x2);
  const minY = Math.min(line.y1, line.y2);
  const offsetX = (viewWidth - spanX * scale) / 2 - minX * scale;
  const offsetY = (viewHeight - spanY * scale) / 2 - minY * scale;

  return {
    x1: offsetX + line.x1 * scale,
    y1: offsetY + line.y1 * scale,
    x2: offsetX + line.x2 * scale,
    y2: offsetY + line.y2 * scale,
  };
}
