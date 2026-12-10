import type { Page } from "@playwright/test";
import type { DayView } from "../src/day/view.ts";
import type { AppInfo, AppSettings } from "../src/settings/model.ts";
import type { ModuleInfo } from "../src/shell/backend.ts";
import type { EditableTemplate, ImportPreview } from "../src/templates/model.ts";

export type ModuleReplies = Record<string, unknown>;

export interface Scenario {
  readonly day: DayView;
  readonly settings: AppSettings;
  readonly info: AppInfo;
  readonly modules: readonly ModuleInfo[];
  readonly template: EditableTemplate;
  readonly routinePreview?: ImportPreview;
  readonly moduleReplies?: ModuleReplies;
  readonly channelMessages?: Record<string, readonly unknown[]>;
}

export async function mockBackend(page: Page, scenario: Scenario): Promise<void> {
  await page.addInitScript((data: Scenario) => {
    const state = { ...data };
    const listeners = new Map<string, number>();
    const replies: Record<string, (args: Record<string, unknown>) => unknown> = {
      day_view: () => state.day,
      day_act: () => state.day,
      settings_get: () => state.settings,
      settings_save: (args) => args["settings"],
      app_info: () => state.info,
      list_modules: () => state.modules,
      set_module_enabled: () => null,
      set_module_setting: () => null,
      template_get: () => state.template,
      template_save: () => [],
      routine_import_pick: () => state.routinePreview ?? null,
      routine_import_confirm: () => [],
      routine_import_cancel: () => null,
      routine_export: () => "routines.tidelog-routine.json",
      "plugin:event|listen": (args) => {
        const handler = args["handler"] as number;
        listeners.set(args["event"] as string, handler);
        return handler;
      },
      "plugin:event|unlisten": () => null,
      autostart_get: () => false,
      autostart_set: () => null,
    };
    const callbacks = new Map<number, (message: unknown) => void>();
    const stream = (command: string, args: Record<string, unknown>) => {
      const messages = data.channelMessages?.[command];
      const channel = args["channel"] as { id?: number } | undefined;
      const deliver = channel?.id === undefined ? undefined : callbacks.get(channel.id);
      if (messages === undefined || deliver === undefined) {
        return;
      }
      window.setTimeout(() => {
        messages.forEach((message, index) => {
          deliver({ message, index });
        });
      }, 50);
    };
    Object.defineProperty(window, "__CADENCE_MOCK__", {
      value: {
        changeTemplateOutside: () => {
          const days = state.template.days;
          state.template = { ...state.template, days: { ...days, sun: days.mon } };
          const handler = listeners.get("template-changed");
          if (handler !== undefined) {
            callbacks.get(handler)?.({ event: "template-changed", id: handler, payload: null });
          }
        },
      },
    });
    Object.defineProperty(window, "__TAURI_INTERNALS__", {
      value: {
        invoke: (command: string, args: Record<string, unknown>) => {
          const canned = data.moduleReplies?.[command];
          if (canned !== undefined) {
            stream(command, args);
            return Promise.resolve(canned);
          }
          const reply = replies[command];
          return reply === undefined
            ? Promise.reject(new Error(`unmocked command ${command}`))
            : Promise.resolve(reply(args));
        },
        transformCallback: (callback: (message: unknown) => void) => {
          const id = callbacks.size + 1;
          callbacks.set(id, callback);
          return id;
        },
        unregisterCallback: (id: number) => {
          callbacks.delete(id);
        },
      },
    });
  }, scenario);
}
