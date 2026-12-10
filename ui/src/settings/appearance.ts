import {
  accentVariables,
  DEFAULT_PRESET,
  isPreset,
  PRESETS,
  type Preset,
  type Scheme,
} from "@tidelog-cadence/tokens";
import type { AccentSetting } from "./model.ts";

export function presetAccent(preset: Preset): AccentSetting {
  return { preset, colors: [PRESETS[preset]], angle: 0 };
}

export function accentHex(accent: AccentSetting): string {
  const first = accent.colors[0];
  if (first !== undefined) {
    return first;
  }
  return isPreset(accent.preset) ? PRESETS[accent.preset] : PRESETS[DEFAULT_PRESET];
}

export function applyAppearance(
  root: HTMLElement,
  appearance: { readonly accent: AccentSetting; readonly scheme: Scheme },
): void {
  root.setAttribute("data-scheme", appearance.scheme);
  for (const [name, value] of Object.entries(
    accentVariables(accentHex(appearance.accent), appearance.scheme),
  )) {
    root.style.setProperty(name, value);
  }
}
