import { invoke } from "@tauri-apps/api/core";
import type { AppInfo, AppSettings } from "./model.ts";

export const getSettings = () => invoke<AppSettings>("settings_get");

export const saveSettings = (settings: AppSettings) =>
  invoke<AppSettings>("settings_save", { settings });

export const getAutostart = () => invoke<boolean>("autostart_get");

export const setAutostart = (enabled: boolean) => invoke<void>("autostart_set", { enabled });

export const getAppInfo = () => invoke<AppInfo>("app_info");

export const openSponsors = () => invoke<void>("open_sponsors");
