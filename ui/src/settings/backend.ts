import { invoke } from "@tauri-apps/api/core";
import type { AppInfo, AppSettings } from "./model.ts";

export const getSettings = () => invoke<AppSettings>("settings_get");

export const saveSettings = (settings: AppSettings) =>
  invoke<AppSettings>("settings_save", { settings });

export const getAppInfo = () => invoke<AppInfo>("app_info");
