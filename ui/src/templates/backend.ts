import { invoke } from "@tauri-apps/api/core";
import type { EditableTemplate, TemplateIssue } from "./model.ts";

export const getTemplate = () => invoke<EditableTemplate>("template_get");

export const saveTemplate = (template: EditableTemplate) =>
  invoke<readonly TemplateIssue[]>("template_save", { template });
