import { modules as registry } from "virtual:cadence-modules";
import type { Locale } from "@tidelog-cadence/module-api";
import { type ModuleViewProps, scopedInvoke } from "@tidelog-cadence/module-api";
import { Card, Label } from "@tidelog-cadence/ui-kit";
import { type ComponentType, lazy, Suspense, useMemo } from "react";
import { translate } from "../i18n.ts";
import { moduleChannel, rawInvoke } from "./backend.ts";

const views = new Map<string, ComponentType<ModuleViewProps>>(
  registry.map((module) => [module.id, lazy(module.load)]),
);

export interface ModuleScreenProps {
  readonly id: string;
  readonly enabled: boolean;
  readonly locale: Locale;
  readonly summoned: number;
}

export function ModuleScreen({ id, enabled, locale, summoned }: ModuleScreenProps) {
  const invoke = useMemo(() => scopedInvoke(id, rawInvoke), [id]);
  const View = views.get(id);
  if (View === undefined || !enabled) {
    return (
      <Card>
        <Label>{translate(locale, "moduleUnavailable")}</Label>
      </Card>
    );
  }
  return (
    <Suspense fallback={<Label>{translate(locale, "loading")}</Label>}>
      <View invoke={invoke} channel={moduleChannel} locale={locale} summoned={summoned} />
    </Suspense>
  );
}
