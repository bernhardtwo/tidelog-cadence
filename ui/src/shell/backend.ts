import { Channel, invoke } from "@tauri-apps/api/core";
import type { ModuleChannelFactory, RawInvoke } from "@tidelog-cadence/module-api";

export type SettingValue = boolean | number | string;

export type SettingSpec =
  | {
      readonly key: string;
      readonly label: string;
      readonly kind: "text";
      readonly default: string;
    }
  | {
      readonly key: string;
      readonly label: string;
      readonly kind: "toggle";
      readonly default: boolean;
    }
  | {
      readonly key: string;
      readonly label: string;
      readonly kind: "number";
      readonly min: number;
      readonly max: number;
      readonly default: number;
    }
  | {
      readonly key: string;
      readonly label: string;
      readonly kind: "choice";
      readonly options: readonly string[];
      readonly default: string;
    };

export interface ModuleInfo {
  readonly id: string;
  readonly title: string;
  readonly version: string;
  readonly author: string;
  readonly license: string;
  readonly route: string;
  readonly shortcut: string | null;
  readonly enabled: boolean;
  readonly network: readonly string[];
  readonly permissions: readonly string[];
  readonly settings: readonly SettingSpec[];
  readonly values: Readonly<Record<string, SettingValue>>;
}

export const rawInvoke: RawInvoke = (command, args) => invoke(command, args);

export const moduleChannel: ModuleChannelFactory = (onMessage) => new Channel(onMessage);

export const listModules = () => invoke<ModuleInfo[]>("list_modules");

export const setModuleEnabled = (id: string, enabled: boolean) =>
  invoke<void>("set_module_enabled", { id, enabled });

export const setModuleSetting = (id: string, key: string, value: SettingValue) =>
  invoke<void>("set_module_setting", { id, key, value });
