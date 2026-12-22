import type { HiddenAreaDto } from "@scambuster/contracts";

export type Size = { width: number; height: number };
export type Point = { left: number; top: number };

function clamp(value: number, min: number, max: number): number {
  return Math.min(Math.max(value, min), max);
}

/** The rectangle between two corners, in whole pixels inside the picture. `null` when it is empty. */
export function areaBetween(from: Point, to: Point, picture: Size): HiddenAreaDto | null {
  const left = Math.floor(clamp(Math.min(from.left, to.left), 0, picture.width));
  const top = Math.floor(clamp(Math.min(from.top, to.top), 0, picture.height));
  const right = Math.ceil(clamp(Math.max(from.left, to.left), 0, picture.width));
  const bottom = Math.ceil(clamp(Math.max(from.top, to.top), 0, picture.height));
  if (right <= left || bottom <= top) return null;
  return { left, top, width: right - left, height: bottom - top };
}

/** A strip in the middle, to move and resize with the keyboard. */
export function middleArea(picture: Size): HiddenAreaDto {
  const width = Math.ceil(picture.width / 2);
  const height = Math.ceil(picture.height / 12);
  return {
    left: Math.floor((picture.width - width) / 2),
    top: Math.floor((picture.height - height) / 2),
    width,
    height,
  };
}

const DIRECTIONS: Record<string, [number, number]> = {
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
  ArrowUp: [0, -1],
  ArrowDown: [0, 1],
};

/** `area` after an arrow key: moved, or resized when `resize` is set. `null` for any other key. */
export function nudgeArea(
  area: HiddenAreaDto,
  key: string,
  resize: boolean,
  picture: Size
): HiddenAreaDto | null {
  const direction = DIRECTIONS[key];
  if (!direction) return null;
  const step = Math.max(1, Math.round(Math.max(picture.width, picture.height) / 100));
  const [across, down] = [direction[0] * step, direction[1] * step];
  if (resize) {
    return {
      ...area,
      width: clamp(area.width + across, step, picture.width - area.left),
      height: clamp(area.height + down, step, picture.height - area.top),
    };
  }
  return {
    ...area,
    left: clamp(area.left + across, 0, picture.width - area.width),
    top: clamp(area.top + down, 0, picture.height - area.height),
  };
}
