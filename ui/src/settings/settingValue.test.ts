import { describe, expect, it } from "vitest";
import type { SettingSpec } from "../shell/backend.ts";
import { coerceSetting } from "./settingValue.ts";

const number: SettingSpec = { key: "n", label: "N", kind: "number", min: 1, max: 5, default: 2 };
const choice: SettingSpec = {
  key: "c",
  label: "C",
  kind: "choice",
  options: ["a", "b"],
  default: "a",
};

describe("coerce setting input", () => {
  it("parses numbers inside the range", () => {
    expect(coerceSetting(number, "3")).toBe(3);
    expect(coerceSetting(number, "9")).toBeUndefined();
    expect(coerceSetting(number, "x")).toBeUndefined();
    expect(coerceSetting(number, "2.5")).toBeUndefined();
  });

  it("accepts only listed choices", () => {
    expect(coerceSetting(choice, "b")).toBe("b");
    expect(coerceSetting(choice, "z")).toBeUndefined();
  });

  it("passes text and toggles through", () => {
    expect(coerceSetting({ key: "t", label: "T", kind: "text", default: "" }, " hi ")).toBe(" hi ");
    expect(coerceSetting({ key: "g", label: "G", kind: "toggle", default: false }, true)).toBe(
      true,
    );
  });
});
