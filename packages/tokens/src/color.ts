export interface Srgb {
  readonly red: number;
  readonly green: number;
  readonly blue: number;
}

export interface Oklch {
  readonly lightness: number;
  readonly chroma: number;
  readonly hue: number;
}

export class InvalidHexError extends Error {
  readonly value: string;

  constructor(value: string) {
    super(`not a #RRGGBB color: ${value}`);
    this.name = "InvalidHexError";
    this.value = value;
  }
}

const HEX = /^#[0-9a-fA-F]{6}$/;

const clamp = (value: number): number => Math.min(Math.max(value, 0), 1);

export const srgb = (red: number, green: number, blue: number): Srgb => ({
  red: clamp(red),
  green: clamp(green),
  blue: clamp(blue),
});

export function fromHex(value: string): Srgb {
  if (!HEX.test(value)) {
    throw new InvalidHexError(value);
  }
  const packed = Number.parseInt(value.slice(1), 16);
  return srgb(((packed >> 16) & 0xff) / 255, ((packed >> 8) & 0xff) / 255, (packed & 0xff) / 255);
}

export function toHex(color: Srgb): string {
  const byte = (channel: number) =>
    Math.round(channel * 255)
      .toString(16)
      .toUpperCase()
      .padStart(2, "0");
  return `#${byte(color.red)}${byte(color.green)}${byte(color.blue)}`;
}

const linear = (channel: number): number =>
  channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;

export function relativeLuminance(color: Srgb): number {
  return 0.2126 * linear(color.red) + 0.7152 * linear(color.green) + 0.0722 * linear(color.blue);
}

export function contrast(first: Srgb, second: Srgb): number {
  const a = relativeLuminance(first);
  const b = relativeLuminance(second);
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

interface Hsl {
  readonly hue: number;
  readonly saturation: number;
  readonly lightness: number;
}

function toHsl(color: Srgb): Hsl {
  const { red, green, blue } = color;
  const maximum = Math.max(red, green, blue);
  const minimum = Math.min(red, green, blue);
  const delta = maximum - minimum;
  const lightness = (maximum + minimum) / 2;
  if (delta <= 0) {
    return { hue: 0, saturation: 0, lightness };
  }
  const saturation = delta / (1 - Math.abs(2 * lightness - 1));
  let hue: number;
  if (maximum === red) {
    hue = ((green - blue) / delta) % 6;
  } else if (maximum === green) {
    hue = (blue - red) / delta + 2;
  } else {
    hue = (red - green) / delta + 4;
  }
  return { hue: (hue * 60 + 360) % 360, saturation, lightness };
}

function fromHsl({ hue, saturation, lightness }: Hsl): Srgb {
  const chroma = (1 - Math.abs(2 * lightness - 1)) * saturation;
  const section = hue / 60;
  const x = chroma * (1 - Math.abs((section % 2) - 1));
  let rgb: [number, number, number];
  if (section < 1) {
    rgb = [chroma, x, 0];
  } else if (section < 2) {
    rgb = [x, chroma, 0];
  } else if (section < 3) {
    rgb = [0, chroma, x];
  } else if (section < 4) {
    rgb = [0, x, chroma];
  } else if (section < 5) {
    rgb = [x, 0, chroma];
  } else {
    rgb = [chroma, 0, x];
  }
  const m = lightness - chroma / 2;
  return srgb(rgb[0] + m, rgb[1] + m, rgb[2] + m);
}

export function darkened(color: Srgb, amount: number): Srgb {
  const hsl = toHsl(color);
  return fromHsl({ ...hsl, lightness: Math.max(0, hsl.lightness - amount) });
}

export function lightened(color: Srgb, amount: number): Srgb {
  const hsl = toHsl(color);
  return fromHsl({ ...hsl, lightness: Math.min(1, hsl.lightness + amount) });
}

export function mixed(color: Srgb, other: Srgb, fraction: number): Srgb {
  return srgb(
    color.red + (other.red - color.red) * fraction,
    color.green + (other.green - color.green) * fraction,
    color.blue + (other.blue - color.blue) * fraction,
  );
}

export function oklch(color: Srgb): Oklch {
  const r = linear(color.red);
  const g = linear(color.green);
  const b = linear(color.blue);
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  const lightness = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
  const a = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const bAxis = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  const hue = ((Math.atan2(bAxis, a) * 180) / Math.PI + 360) % 360;
  return { lightness: lightness * 100, chroma: Math.hypot(a, bAxis), hue };
}
