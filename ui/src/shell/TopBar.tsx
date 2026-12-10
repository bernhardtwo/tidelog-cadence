import type { Locale } from "@tidelog-cadence/module-api";
import { Brand, TabButton } from "@tidelog-cadence/ui-kit";
import { translate } from "../i18n.ts";
import type { ModuleInfo } from "./backend.ts";
import type { Route } from "./navigation.ts";

export interface TopBarProps {
  readonly route: Route;
  readonly locale: Locale;
  readonly modules: readonly ModuleInfo[];
  readonly summary?: string;
  readonly onNavigate: (route: Route) => void;
}

interface Pill {
  readonly key: string;
  readonly label: string;
  readonly route: Route;
}

function isActive(current: Route, target: Route): boolean {
  if (current.kind === "module" && target.kind === "module") {
    return current.id === target.id;
  }
  return current.kind === target.kind;
}

export function TopBar({ route, locale, modules, summary, onNavigate }: TopBarProps) {
  const pills: Pill[] = [
    { key: "today", label: translate(locale, "today"), route: { kind: "today" } },
    { key: "templates", label: translate(locale, "templates"), route: { kind: "templates" } },
    { key: "settings", label: translate(locale, "settings"), route: { kind: "settings" } },
    ...modules
      .filter((module) => module.enabled)
      .map((module) => ({
        key: module.id,
        label: module.title,
        route: { kind: "module", id: module.id } as const,
      })),
  ];
  return (
    <header className="flex h-18 shrink-0 items-center gap-6 border-b border-line px-6">
      <Brand product="Cadence" />
      <nav className="flex min-w-0 gap-2 overflow-x-auto" aria-label="Screens">
        {pills.map((pill) => (
          <TabButton
            key={pill.key}
            active={isActive(route, pill.route)}
            onClick={() => onNavigate(pill.route)}
          >
            {pill.label}
          </TabButton>
        ))}
      </nav>
      {summary === undefined ? null : (
        <span className="ml-auto shrink-0 font-mono font-medium tabular-nums tracking-mono text-text-soft">
          {summary}
        </span>
      )}
    </header>
  );
}
