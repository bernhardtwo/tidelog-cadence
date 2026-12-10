import type { BlockStateName } from "./view.ts";

export const LAYOUT = { gap: 8, blockMin: 56, currentMin: 240 } as const;

interface Sized {
  readonly durationMinutes: number;
  readonly state: BlockStateName;
  readonly current: boolean;
}

export function barHeights(blocks: readonly Sized[], height: number): (number | null)[] {
  const total = Math.max(
    1,
    blocks
      .filter((block) => block.state !== "skipped")
      .reduce((sum, block) => sum + Math.max(1, block.durationMinutes), 0),
  );
  const available = height - Math.max(0, blocks.length - 1) * LAYOUT.gap;
  return blocks.map((block) => {
    if (block.state === "skipped") {
      return null;
    }
    if (block.state === "done") {
      return LAYOUT.blockMin;
    }
    const proportional = Math.round((Math.max(1, block.durationMinutes) * available) / total);
    const minimum = block.current ? LAYOUT.currentMin : LAYOUT.blockMin;
    return Math.max(minimum, proportional);
  });
}
