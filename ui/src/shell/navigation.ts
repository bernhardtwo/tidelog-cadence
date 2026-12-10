export type Route =
  | { readonly kind: "today" }
  | { readonly kind: "focus" }
  | { readonly kind: "templates" }
  | { readonly kind: "settings" }
  | { readonly kind: "module"; readonly id: string };

const CORE = new Set(["today", "focus", "templates", "settings"]);
const MODULE_ID = /^[a-z][a-z0-9_]*$/;

export function parseRoute(hash: string): Route {
  const name = hash.replace(/^#\/?/, "");
  if (CORE.has(name)) {
    return { kind: name as "today" | "focus" | "templates" | "settings" };
  }
  if (MODULE_ID.test(name)) {
    return { kind: "module", id: name };
  }
  return { kind: "today" };
}

export function formatRoute(route: Route): string {
  return route.kind === "module" ? `#/${route.id}` : `#/${route.kind}`;
}
