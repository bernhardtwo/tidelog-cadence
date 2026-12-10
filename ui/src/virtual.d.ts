declare module "virtual:cadence-modules" {
  import type { ModuleViewProps } from "@tidelog-cadence/module-api";
  import type { ComponentType } from "react";

  export const modules: ReadonlyArray<{
    id: string;
    title: string;
    route: string;
    load: () => Promise<{ default: ComponentType<ModuleViewProps> }>;
  }>;
}
