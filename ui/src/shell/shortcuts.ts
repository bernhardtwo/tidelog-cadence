export interface KeyPress {
  readonly key: string;
  readonly metaKey: boolean;
  readonly ctrlKey: boolean;
  readonly shiftKey: boolean;
  readonly altKey: boolean;
}

interface Shortcutted {
  readonly id: string;
  readonly enabled: boolean;
  readonly shortcut: string | null;
}

export function shortcutTarget(
  press: KeyPress,
  modules: readonly Shortcutted[],
  mac: boolean,
): string | null {
  const primary = mac ? press.metaKey && !press.ctrlKey : press.ctrlKey && !press.metaKey;
  if (!primary || press.shiftKey || press.altKey) {
    return null;
  }
  const wanted = `mod+${press.key.toLowerCase()}`;
  return modules.find((module) => module.enabled && module.shortcut === wanted)?.id ?? null;
}

export function isMac(platform: string): boolean {
  return /mac/i.test(platform);
}
