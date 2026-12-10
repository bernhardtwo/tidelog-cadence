import type { Locale } from "@tidelog-cadence/module-api";

const en = {
  today: "Today",
  focus: "Focus",
  templates: "Templates",
  settings: "Settings",
  blockRange: "{start} to {end}",
  modules: "Modules",
  modulesHint: "Each module adds a screen. Turning one off takes effect at once.",
  moduleEnabled: "On",
  moduleDisabled: "Off",
  moduleNetwork: "Reaches {hosts}",
  moduleNoNetwork: "No network",
  moduleBy: "{version} by {author}, {license}",
  moduleUnavailable: "This module is off. Turn it on in Settings.",
  loading: "Loading",
} as const;

export type MessageKey = keyof typeof en;

const es: Record<MessageKey, string> = {
  today: "Hoy",
  focus: "Foco",
  templates: "Plantillas",
  settings: "Ajustes",
  blockRange: "{start} a {end}",
  modules: "Módulos",
  modulesHint: "Cada módulo agrega una pantalla. Apagarlo tiene efecto de inmediato.",
  moduleEnabled: "Encendido",
  moduleDisabled: "Apagado",
  moduleNetwork: "Se conecta a {hosts}",
  moduleNoNetwork: "Sin red",
  moduleBy: "{version} de {author}, {license}",
  moduleUnavailable: "Este módulo está apagado. Enciéndelo en Ajustes.",
  loading: "Cargando",
};

export const MESSAGES: Record<Locale, Record<MessageKey, string>> = { en, es };

export type LanguageSetting = "system" | Locale;

export function translate(
  locale: Locale,
  key: MessageKey,
  values: Readonly<Record<string, string | number>> = {},
): string {
  return MESSAGES[locale][key].replace(/\{(\w+)\}/g, (match, name: string) =>
    Object.hasOwn(values, name) ? String(values[name]) : match,
  );
}

export function resolveLocale(setting: LanguageSetting, preferred: readonly string[]): Locale {
  if (setting !== "system") {
    return setting;
  }
  const match = preferred
    .map((tag) => tag.toLowerCase().split("-")[0])
    .find((language) => language === "en" || language === "es");
  return match === "es" ? "es" : "en";
}
