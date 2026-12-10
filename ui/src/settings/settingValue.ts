import type { SettingSpec, SettingValue } from "../shell/backend.ts";

export function coerceSetting(
  spec: SettingSpec,
  input: string | boolean,
): SettingValue | undefined {
  switch (spec.kind) {
    case "toggle":
      return typeof input === "boolean" ? input : undefined;
    case "text":
      return typeof input === "string" ? input : undefined;
    case "number": {
      if (typeof input !== "string" || !/^-?\d+$/.test(input.trim())) {
        return undefined;
      }
      const value = Number.parseInt(input, 10);
      return value >= spec.min && value <= spec.max ? value : undefined;
    }
    case "choice":
      return typeof input === "string" && spec.options.includes(input) ? input : undefined;
  }
}
