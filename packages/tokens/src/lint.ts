import tokens from "../tokens.json" with { type: "json" };

export type ViolationKind = "color" | "font" | "radius";

export interface Violation {
  readonly path: string;
  readonly line: number;
  readonly kind: ViolationKind;
  readonly text: string;
}

const RADIUS_TOKENS = new Set([...Object.keys(tokens.radius), "none"]);

const COLOR_PATTERNS = [/#[0-9a-fA-F]{3,8}\b/, /\b(?:rgba?|hsla?|oklch|oklab|lab|lch|hwb)\(/];

const FONT_PATTERNS = [
  /font-family\s*:\s*(?!\s*(?:var\(--tc-font-[a-z]+\)|inherit|initial)\s*[;}])/,
  /fontFamily\s*:/,
  /\bfont-\[/,
];

const RADIUS_DECLARATION =
  /(?:border(?:-[a-z]+)*-radius|borderRadius|border\w*Radius)\s*:\s*([^;}\n,]+)/;
const RADIUS_CLASS = /(?<![\w-])rounded(?:-[trblse]{1,2})?(?:-([\w[\].]+))?(?![\w-])/g;

function radiusViolation(line: string): boolean {
  const declaration = RADIUS_DECLARATION.exec(line);
  if (declaration?.[1] !== undefined) {
    const value = declaration[1].trim().replace(/^["']|["']$/g, "");
    if (!/^(?:0|0px|inherit|initial|var\(--tc-radius-[a-z]+\))$/.test(value)) {
      return true;
    }
  }
  for (const match of line.matchAll(RADIUS_CLASS)) {
    const name = match[1];
    if (name === undefined || !RADIUS_TOKENS.has(name)) {
      return true;
    }
  }
  return false;
}

export function lintSource(path: string, text: string): Violation[] {
  const violations: Violation[] = [];
  text.split("\n").forEach((line, index) => {
    const push = (kind: ViolationKind) =>
      violations.push({ path, line: index + 1, kind, text: line.trim() });
    if (COLOR_PATTERNS.some((pattern) => pattern.test(line))) {
      push("color");
    }
    if (FONT_PATTERNS.some((pattern) => pattern.test(line))) {
      push("font");
    }
    if (radiusViolation(line)) {
      push("radius");
    }
  });
  return violations;
}
