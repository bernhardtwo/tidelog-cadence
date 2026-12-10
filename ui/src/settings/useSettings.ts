import { useCallback, useEffect, useState } from "react";
import { applyAppearance } from "./appearance.ts";
import { getAppInfo, getSettings, saveSettings } from "./backend.ts";
import type { AppInfo, AppSettings } from "./model.ts";

export function useSettings(): [AppSettings | null, AppInfo | null, (next: AppSettings) => void] {
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [info, setInfo] = useState<AppInfo | null>(null);
  useEffect(() => {
    void getSettings().then(setSettings);
    void getAppInfo().then(setInfo);
  }, []);
  useEffect(() => {
    if (settings !== null) {
      applyAppearance(document.documentElement, settings.appearance);
    }
  }, [settings]);
  const update = useCallback((next: AppSettings) => {
    setSettings(next);
    void saveSettings(next).then(setSettings);
  }, []);
  return [settings, info, update];
}
