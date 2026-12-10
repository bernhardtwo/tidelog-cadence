import { listen } from "@tauri-apps/api/event";
import type { Locale } from "@tidelog-cadence/module-api";
import { formatDuration } from "@tidelog-cadence/ui-kit";
import { useCallback, useEffect, useState } from "react";
import { FocusScreen } from "./day/FocusScreen.tsx";
import { PromptOverlay } from "./day/PromptOverlay.tsx";
import { TodayScreen } from "./day/TodayScreen.tsx";
import { useDay } from "./day/useDay.ts";
import { resolveLocale, translate } from "./i18n.ts";
import { getAutostart, openSponsors, setAutostart } from "./settings/backend.ts";
import { SettingsScreen } from "./settings/SettingsScreen.tsx";
import { useSettings } from "./settings/useSettings.ts";
import {
  listModules,
  type ModuleInfo,
  type SettingValue,
  setModuleEnabled,
  setModuleSetting,
} from "./shell/backend.ts";
import { ModuleScreen } from "./shell/ModuleScreen.tsx";
import { isMac, shortcutTarget } from "./shell/shortcuts.ts";
import { TopBar } from "./shell/TopBar.tsx";
import { useRoute } from "./shell/useRoute.ts";
import {
  cancelRoutineImport,
  confirmRoutineImport,
  exportRoutines,
  getTemplate,
  pickRoutineImport,
  saveTemplate,
} from "./templates/backend.ts";
import type { EditableTemplate } from "./templates/model.ts";
import { TemplatesScreen } from "./templates/TemplatesScreen.tsx";

export function App() {
  const [route, navigate] = useRoute();
  const [day, dispatch] = useDay();
  const [settings, info, updateSettings] = useSettings();
  const [modules, setModules] = useState<readonly ModuleInfo[]>([]);
  const [template, setTemplate] = useState<EditableTemplate | null>(null);
  const [templateRevision, setTemplateRevision] = useState(0);
  useEffect(() => {
    const stop = listen("template-changed", () => {
      void getTemplate().then(setTemplate);
    });
    return () => {
      void stop.then((unlisten) => unlisten());
    };
  }, []);
  const [launchAtLogin, setLaunchAtLogin] = useState(false);
  const [summoned, setSummoned] = useState(0);
  useEffect(() => {
    const mac = isMac(navigator.userAgent);
    const onKey = (event: KeyboardEvent) => {
      const id = shortcutTarget(event, modules, mac);
      if (id !== null) {
        event.preventDefault();
        navigate({ kind: "module", id });
        setSummoned((count) => count + 1);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [modules, navigate]);
  const locale: Locale = resolveLocale(settings?.language ?? "system", navigator.languages);
  const refreshModules = useCallback(() => {
    void listModules().then(setModules);
  }, []);
  useEffect(refreshModules, [refreshModules]);
  useEffect(() => {
    void getAutostart().then(setLaunchAtLogin);
  }, []);
  const changeLaunchAtLogin = (enabled: boolean) =>
    void setAutostart(enabled).then(() => setLaunchAtLogin(enabled));
  useEffect(() => {
    if (route.kind === "templates") {
      void getTemplate().then(setTemplate);
    }
  }, [route.kind]);
  useEffect(() => {
    document.documentElement.lang = locale;
  }, [locale]);
  const toggleModule = (id: string, enabled: boolean) =>
    void setModuleEnabled(id, enabled).then(refreshModules);
  const moduleSetting = (id: string, key: string, value: SettingValue) =>
    void setModuleSetting(id, key, value).then(refreshModules);
  const saveDraft = async (draft: EditableTemplate) => {
    const issues = await saveTemplate(draft);
    if (issues.length === 0) {
      setTemplate(draft);
    }
    return issues;
  };
  const exitFocus = useCallback(() => navigate({ kind: "today" }), [navigate]);
  const summary =
    day === null
      ? undefined
      : translate(locale, "doneOfTarget", {
          done: formatDuration(day.summary.doneMinutes),
          target: formatDuration(day.summary.targetMinutes),
        });
  return (
    <div className="flex h-full flex-col">
      {route.kind === "focus" ? null : (
        <TopBar
          route={route}
          locale={locale}
          modules={modules}
          onNavigate={navigate}
          {...(summary === undefined ? {} : { summary })}
        />
      )}
      <main
        className={
          route.kind === "focus"
            ? "flex min-h-0 flex-1 flex-col gap-4 px-10 pb-10"
            : "flex min-h-0 flex-1 flex-col gap-4 p-6"
        }
      >
        {route.kind === "module" ? (
          <ModuleScreen
            id={route.id}
            locale={locale}
            summoned={summoned}
            enabled={modules.some((module) => module.id === route.id && module.enabled)}
          />
        ) : route.kind === "settings" ? (
          settings === null || info === null ? null : (
            <SettingsScreen
              locale={locale}
              settings={settings}
              info={info}
              modules={modules}
              launchAtLogin={launchAtLogin}
              onLaunchAtLogin={changeLaunchAtLogin}
              onChange={updateSettings}
              onToggleModule={toggleModule}
              onModuleSetting={moduleSetting}
              onOpenSponsors={() => void openSponsors()}
            />
          )
        ) : route.kind === "templates" ? (
          template === null ? null : (
            <TemplatesScreen
              key={templateRevision}
              locale={locale}
              saved={template}
              onSave={saveDraft}
              transfer={{
                actions: {
                  pick: pickRoutineImport,
                  confirm: confirmRoutineImport,
                  cancel: cancelRoutineImport,
                  export: exportRoutines,
                },
                onImported: () =>
                  void getTemplate().then((next) => {
                    setTemplate(next);
                    setTemplateRevision((revision) => revision + 1);
                  }),
              }}
            />
          )
        ) : day === null ? null : route.kind === "focus" ? (
          <FocusScreen day={day} locale={locale} onAction={dispatch} onExit={exitFocus} />
        ) : (
          <TodayScreen
            day={day}
            locale={locale}
            onAction={dispatch}
            onFocus={() => navigate({ kind: "focus" })}
          />
        )}
      </main>
      {day?.prompt == null ? null : (
        <PromptOverlay
          key={`${day.prompt.kind}-${day.prompt.index}`}
          prompt={day.prompt}
          locale={locale}
          onAction={dispatch}
        />
      )}
    </div>
  );
}
