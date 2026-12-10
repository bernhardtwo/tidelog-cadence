import type { Locale } from "@tidelog-cadence/module-api";
import { useCallback, useEffect, useState } from "react";
import { resolveLocale } from "./i18n.ts";
import { ModulesSection } from "./settings/ModulesSection.tsx";
import {
  listModules,
  type ModuleInfo,
  type SettingValue,
  setModuleEnabled,
  setModuleSetting,
} from "./shell/backend.ts";
import { ModuleScreen } from "./shell/ModuleScreen.tsx";
import { TopBar } from "./shell/TopBar.tsx";
import { useRoute } from "./shell/useRoute.ts";

export function App() {
  const [route, navigate] = useRoute();
  const [modules, setModules] = useState<readonly ModuleInfo[]>([]);
  const locale: Locale = resolveLocale("system", navigator.languages);
  const refresh = useCallback(() => {
    void listModules().then(setModules);
  }, []);
  useEffect(refresh, [refresh]);
  const toggle = (id: string, enabled: boolean) => void setModuleEnabled(id, enabled).then(refresh);
  const setting = (id: string, key: string, value: SettingValue) =>
    void setModuleSetting(id, key, value).then(refresh);
  return (
    <div className="flex min-h-full flex-col gap-4 px-10 pb-10">
      <TopBar route={route} locale={locale} modules={modules} onNavigate={navigate} />
      <main className="flex flex-1 flex-col gap-4">
        {route.kind === "module" ? (
          <ModuleScreen
            id={route.id}
            locale={locale}
            enabled={modules.some((module) => module.id === route.id && module.enabled)}
          />
        ) : (
          <ModulesSection locale={locale} modules={modules} onToggle={toggle} onSetting={setting} />
        )}
      </main>
    </div>
  );
}
