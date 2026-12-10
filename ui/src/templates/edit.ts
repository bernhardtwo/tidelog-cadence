import type { DayTemplate, EditableTemplate, TemplateBlock, Weekday } from "./model.ts";

const NEW_DAY: DayTemplate = { dayStart: "09:00", dayCutoff: "23:00", blocks: [] };

function withDay(
  template: EditableTemplate,
  weekday: Weekday,
  day: DayTemplate | null,
): EditableTemplate {
  return { ...template, days: { ...template.days, [weekday]: day } };
}

function withBlocks(
  template: EditableTemplate,
  weekday: Weekday,
  change: (blocks: readonly TemplateBlock[]) => readonly TemplateBlock[],
): EditableTemplate {
  const day = template.days[weekday];
  if (day === null) {
    return template;
  }
  return withDay(template, weekday, { ...day, blocks: change(day.blocks) });
}

export function addBlock(template: EditableTemplate, weekday: Weekday): EditableTemplate {
  const activity = template.activities[0]?.id ?? "work";
  return withBlocks(template, weekday, (blocks) => [
    ...blocks,
    { activity, kind: "flexible", duration: 30 },
  ]);
}

export function updateBlock(
  template: EditableTemplate,
  weekday: Weekday,
  index: number,
  change: Partial<TemplateBlock>,
): EditableTemplate {
  return withBlocks(template, weekday, (blocks) =>
    blocks.map((block, at) => (at === index ? { ...block, ...change } : block)),
  );
}

export function replaceBlock(
  template: EditableTemplate,
  weekday: Weekday,
  index: number,
  block: TemplateBlock,
): EditableTemplate {
  return withBlocks(template, weekday, (blocks) =>
    blocks.map((current, at) => (at === index ? block : current)),
  );
}

export function removeBlock(
  template: EditableTemplate,
  weekday: Weekday,
  index: number,
): EditableTemplate {
  return withBlocks(template, weekday, (blocks) => blocks.filter((_, at) => at !== index));
}

export function moveBlock(
  template: EditableTemplate,
  weekday: Weekday,
  index: number,
  offset: -1 | 1,
): EditableTemplate {
  const blocks = template.days[weekday]?.blocks ?? [];
  const target = index + offset;
  const moving = blocks[index];
  const other = blocks[target];
  if (moving === undefined || other === undefined) {
    return template;
  }
  return withBlocks(template, weekday, (current) =>
    current.map((block, at) => (at === index ? other : at === target ? moving : block)),
  );
}

export function makeFreeDay(template: EditableTemplate, weekday: Weekday): EditableTemplate {
  return withDay(template, weekday, null);
}

export function planDay(template: EditableTemplate, weekday: Weekday): EditableTemplate {
  return withDay(template, weekday, NEW_DAY);
}

export function updateDay(
  template: EditableTemplate,
  weekday: Weekday,
  change: Partial<Pick<DayTemplate, "dayStart" | "dayCutoff">>,
): EditableTemplate {
  const day = template.days[weekday];
  return day === null ? template : withDay(template, weekday, { ...day, ...change });
}

export function copyMondayToWeekdays(template: EditableTemplate): EditableTemplate {
  const monday = template.days.mon;
  return {
    ...template,
    days: { ...template.days, tue: monday, wed: monday, thu: monday, fri: monday },
  };
}
