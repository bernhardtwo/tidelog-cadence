import { invoke } from "@tauri-apps/api/core";
import type { EditableTemplate, ImportPreview, TemplateIssue } from "./model.ts";

export const getTemplate = () => invoke<EditableTemplate>("template_get");

export const saveTemplate = (template: EditableTemplate) =>
  invoke<readonly TemplateIssue[]>("template_save", { template });

export const pickRoutineImport = () => invoke<ImportPreview | null>("routine_import_pick");

export const confirmRoutineImport = () =>
  invoke<readonly TemplateIssue[]>("routine_import_confirm");

export const cancelRoutineImport = () => invoke<null>("routine_import_cancel");

export const exportRoutines = () => invoke<string | null>("routine_export");
