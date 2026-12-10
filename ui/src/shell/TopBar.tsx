import type { Locale } from "@tidelog-cadence/module-api";
import { cx, FOCUS_RING } from "@tidelog-cadence/ui-kit";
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
    <header className="flex h-18 items-center gap-10">
      <span className="font-display font-bold text-title uppercase tracking-display">Cadence</span>
      <nav className="flex gap-1" aria-label="Screens">
        {pills.map((pill) => {
          const active = isActive(route, pill.route);
          return (
            <button
              key={pill.key}
              type="button"
              aria-current={active ? "page" : undefined}
              onClick={() => onNavigate(pill.route)}
              className={cx(
                "h-11 cursor-pointer rounded-pill px-5 font-body font-semibold text-label uppercase tracking-label transition-colors",
                FOCUS_RING,
                active ? "bg-text text-bg" : "text-text-soft",
              )}
            >
              {pill.label}
            </button>
          );
        })}
      </nav>
      {summary === undefined ? null : (
        <span className="ml-auto font-mono font-medium tabular-nums text-text-muted">
          {summary}
        </span>
      )}
    </header>
  );
}
