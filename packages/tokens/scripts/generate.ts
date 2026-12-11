import { writeFileSync } from "node:fs";
import { renderBrandTs } from "../src/brand.ts";
import { renderThemeCss, renderTokensCss } from "../src/css.ts";

const target = (name: string) => new URL(`../generated/${name}`, import.meta.url);

writeFileSync(target("tokens.css"), renderTokensCss());
writeFileSync(target("theme.css"), renderThemeCss());
writeFileSync(target("brand.ts"), renderBrandTs());
