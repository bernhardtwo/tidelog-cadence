import type { BlockStateName } from "./view.ts";

export const LAYOUT = { gap: 8, blockMin: 72, currentMin: 240, restRow: 72 } as const;

interface Sized {
  readonly durationMinutes: number;
  readonly state: BlockStateName;
  readonly current: boolean;
  readonly work: boolean;
}

export function barHeights(blocks: readonly Sized[], height: number): (number | null)[] {
  const total = Math.max(
    1,
    blocks
      .filter((block) => block.state !== "skipped" && block.work)
      .reduce((sum, block) => sum + Math.max(1, block.durationMinutes), 0),
  );
  const rest = blocks.filter((block) => block.state !== "skipped" && !block.work).length;
  const available = height - Math.max(0, blocks.length - 1) * LAYOUT.gap - rest * LAYOUT.restRow;
  return blocks.map((block) => {
    if (block.state === "skipped" || !block.work) {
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
