import type { Locale, ModuleViewProps } from "@tidelog-cadence/module-api";
import { Button, Card, Label } from "@tidelog-cadence/ui-kit";
import { useCallback, useEffect, useId, useRef, useState } from "react";

interface Note {
  readonly id: number;
  readonly text: string;
  readonly created: number;
  readonly updated: number;
}

const TEXT: Record<
  Locale,
  {
    title: string;
    field: string;
    save: string;
    update: string;
    cancel: string;
    edit: string;
    remove: string;
    hint: string;
    empty: string;
  }
> = {
  en: {
    title: "Notes",
    field: "New note",
    save: "Save",
    update: "Update",
    cancel: "Cancel",
    edit: "Edit",
    remove: "Delete",
    hint: "Cmd or Ctrl and Enter to save",
    empty: "No notes yet",
  },
  es: {
    title: "Notas",
    field: "Nota nueva",
    save: "Guardar",
    update: "Actualizar",
    cancel: "Cancelar",
    edit: "Editar",
    remove: "Borrar",
    hint: "Cmd o Ctrl y Enter para guardar",
    empty: "Todavía no hay notas",
  },
};

function when(seconds: number, locale: Locale): string {
  return new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short" }).format(
    new Date(seconds * 1000),
  );
}

export default function Notes({ invoke, locale, summoned }: ModuleViewProps) {
  const text = TEXT[locale];
  const fieldId = useId();
  const field = useRef<HTMLTextAreaElement>(null);
  const [notes, setNotes] = useState<readonly Note[]>([]);
  const [draft, setDraft] = useState("");
  const [editing, setEditing] = useState<number | null>(null);
  const refresh = useCallback(async () => {
    setNotes(await invoke<Note[]>("list_notes"));
  }, [invoke]);
  useEffect(() => {
    void refresh();
  }, [refresh]);
  useEffect(() => {
    if (summoned > 0) {
      field.current?.focus();
    }
  }, [summoned]);
  const submit = async () => {
    if (draft.trim() === "") {
      return;
    }
    if (editing === null) {
      await invoke("add_note", { text: draft });
    } else {
      await invoke("update_note", { id: editing, text: draft });
    }
    setDraft("");
    setEditing(null);
    await refresh();
  };
  const remove = async (id: number) => {
    await invoke("remove_note", { id });
    await refresh();
  };
  return (
    <div className="grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_minmax(0,1fr)] items-start gap-6">
      <Card title={text.title}>
        <label htmlFor={fieldId}>
          <Label>{text.field}</Label>
        </label>
        <textarea
          id={fieldId}
          ref={field}
          value={draft}
          rows={8}
          onChange={(event) => setDraft(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
              event.preventDefault();
              void submit();
            }
          }}
          className="min-h-48 resize-y rounded-base border-2 border-field bg-bg p-3 font-body text-body text-text outline-none focus-visible:outline-3 focus-visible:outline-focus"
        />
        <div className="flex items-center gap-3">
          <Button kind="primary" onClick={() => void submit()}>
            {editing === null ? text.save : text.update}
          </Button>
          {editing === null ? null : (
            <Button
              kind="outline"
              onClick={() => {
                setEditing(null);
                setDraft("");
              }}
            >
              {text.cancel}
            </Button>
          )}
          <Label className="ml-auto">{text.hint}</Label>
        </div>
      </Card>
      <ul className="m-0 flex min-h-0 list-none flex-col gap-2 overflow-y-auto p-0">
        {notes.length === 0 ? (
          <Label>{text.empty}</Label>
        ) : (
          notes.map((note) => (
            <li
              key={note.id}
              className="flex flex-col gap-2 rounded-base border-2 border-transparent bg-surface px-4 py-3"
            >
              <p className="m-0 whitespace-pre-wrap font-body text-body text-text">{note.text}</p>
              <div className="flex items-center gap-3">
                <time className="font-mono text-caption tabular-nums text-text-muted">
                  {when(note.updated, locale)}
                </time>
                <Button
                  className="ml-auto"
                  kind="outline"
                  aria-label={`${text.edit} ${note.text}`}
                  onClick={() => {
                    setEditing(note.id);
                    setDraft(note.text);
                    field.current?.focus();
                  }}
                >
                  {text.edit}
                </Button>
                <Button
                  kind="outline"
                  aria-label={`${text.remove} ${note.text}`}
                  onClick={() => void remove(note.id)}
                >
                  {text.remove}
                </Button>
              </div>
            </li>
          ))
        )}
      </ul>
    </div>
  );
}
