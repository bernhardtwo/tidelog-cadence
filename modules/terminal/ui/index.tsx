import "@xterm/xterm/css/xterm.css";
import type {
  Locale,
  ModuleChannelFactory,
  ModuleInvoke,
  ModuleViewProps,
} from "@tidelog-cadence/module-api";
import { Button, cx, Label } from "@tidelog-cadence/ui-kit";
import { FitAddon } from "@xterm/addon-fit";
import { WebglAddon } from "@xterm/addon-webgl";
import { Terminal } from "@xterm/xterm";
import { useCallback, useEffect, useId, useRef, useSyncExternalStore } from "react";
import { terminalFont, terminalTheme } from "./theme.ts";

type ActivityState = "idle" | "working" | "finished";

type SessionMessage =
  | { readonly kind: "output"; readonly data: string }
  | { readonly kind: "exit"; readonly code: number | null }
  | { readonly kind: "error"; readonly message: string };

interface SessionInfo {
  readonly id: number;
  readonly state: ActivityState;
  readonly exited: boolean;
}

interface Session {
  readonly key: number;
  readonly terminal: Terminal;
  readonly fit: FitAddon;
  readonly host: HTMLDivElement;
  readonly id: number | null;
  readonly exited: boolean;
  readonly state: ActivityState;
}

interface Snapshot {
  readonly sessions: readonly Session[];
  readonly active: number | null;
}

interface Text {
  readonly title: string;
  readonly newSession: string;
  readonly newLabel: string;
  readonly close: string;
  readonly closeLabel: string;
  readonly session: (number: number) => string;
  readonly empty: string;
  readonly exited: string;
  readonly ended: string;
  readonly failed: string;
  readonly working: string;
  readonly finished: string;
}

const TEXT: Record<Locale, Text> = {
  en: {
    title: "Terminal sessions",
    newSession: "New",
    newLabel: "New session",
    close: "Close",
    closeLabel: "Close session",
    session: (number) => `Shell ${number}`,
    empty: "No sessions. Press New to start a shell.",
    exited: "Process exited",
    ended: "Exited",
    failed: "Could not start a shell",
    working: "Working",
    finished: "Done",
  },
  es: {
    title: "Sesiones de terminal",
    newSession: "Nueva",
    newLabel: "Nueva sesión",
    close: "Cerrar",
    closeLabel: "Cerrar sesión",
    session: (number) => `Sesión ${number}`,
    empty: "No hay sesiones. Pulsa Nueva para abrir un shell.",
    exited: "El proceso terminó",
    ended: "Terminada",
    failed: "No se pudo abrir un shell",
    working: "Trabajando",
    finished: "Listo",
  },
};

const POLL_MS = 2000;

export class SessionStore {
  #snapshot: Snapshot = { sessions: [], active: null };
  #listeners = new Set<() => void>();
  #counter = 0;
  started = false;

  readonly subscribe = (listener: () => void) => {
    this.#listeners.add(listener);
    return () => {
      this.#listeners.delete(listener);
    };
  };

  readonly get = (): Snapshot => this.#snapshot;

  nextKey(): number {
    this.#counter += 1;
    return this.#counter;
  }

  set(next: Snapshot) {
    this.#snapshot = next;
    for (const listener of this.#listeners) {
      listener();
    }
  }

  find(key: number | null): Session | undefined {
    return this.#snapshot.sessions.find((session) => session.key === key);
  }

  update(key: number, change: Partial<Pick<Session, "id" | "exited" | "state">>) {
    this.set({
      ...this.#snapshot,
      sessions: this.#snapshot.sessions.map((session) =>
        session.key === key ? { ...session, ...change } : session,
      ),
    });
  }
}

function drawWithWebgl(terminal: Terminal): boolean {
  try {
    terminal.loadAddon(new WebglAddon());
    return true;
  } catch {
    return false;
  }
}

function bytes(data: string): Uint8Array {
  return Uint8Array.from(atob(data), (character) => character.charCodeAt(0));
}

function openSession(
  store: SessionStore,
  invoke: ModuleInvoke,
  channel: ModuleChannelFactory,
  text: Text,
  panel: HTMLElement | null,
) {
  const style = getComputedStyle(document.documentElement);
  const font = terminalFont(style);
  const terminal = new Terminal({
    theme: terminalTheme(style),
    fontSize: font.size,
    cursorBlink: true,
  });
  if (font.family !== undefined) {
    terminal.options.fontFamily = font.family;
  }
  const fit = new FitAddon();
  terminal.loadAddon(fit);
  const host = document.createElement("div");
  host.className = "h-full w-full";
  const key = store.nextKey();
  store.set({
    sessions: [
      ...store.get().sessions,
      { key, terminal, fit, host, id: null, exited: false, state: "idle" },
    ],
    active: key,
  });
  panel?.replaceChildren(host);
  terminal.open(host);
  drawWithWebgl(terminal);
  fit.fit();
  terminal.focus();
  const receive = (message: SessionMessage) => {
    if (message.kind === "output") {
      terminal.write(bytes(message.data));
    } else if (message.kind === "exit") {
      terminal.write(`\r\n[${text.exited}]\r\n`);
      store.update(key, { exited: true, state: "finished" });
    } else {
      terminal.write(`\r\n${message.message}\r\n`);
    }
  };
  const live = () => {
    const session = store.find(key);
    return session !== undefined && session.id !== null && !session.exited ? session.id : null;
  };
  invoke<number>("open_session", {
    cols: terminal.cols,
    rows: terminal.rows,
    channel: channel<SessionMessage>(receive),
  }).then(
    (id) => {
      if (store.find(key) === undefined) {
        void invoke("close", { id });
        return;
      }
      store.update(key, { id });
      terminal.onData((data) => {
        const current = live();
        if (current !== null) {
          void invoke("write", { id: current, data });
        }
      });
      terminal.onBinary((data) => {
        const current = live();
        if (current !== null) {
          void invoke("write", { id: current, data: btoa(data), encoding: "base64" });
        }
      });
      terminal.onResize(({ cols, rows }) => {
        const current = live();
        if (current !== null) {
          void invoke("resize", { id: current, cols, rows });
        }
      });
    },
    (error: unknown) => {
      terminal.write(`${text.failed}: ${String(error)}\r\n`);
      store.update(key, { exited: true });
    },
  );
}

function closeSession(store: SessionStore, invoke: ModuleInvoke, key: number) {
  const { sessions, active } = store.get();
  const index = sessions.findIndex((session) => session.key === key);
  const session = sessions[index];
  if (session === undefined) {
    return;
  }
  if (session.id !== null) {
    invoke("close", { id: session.id }).catch(() => undefined);
  }
  session.terminal.dispose();
  session.host.remove();
  const rest = sessions.filter((other) => other.key !== key);
  const next = active === key ? (rest[Math.min(index, rest.length - 1)]?.key ?? null) : active;
  store.set({ sessions: rest, active: next });
}

function badge(session: Session, text: Text): string | null {
  if (session.exited) {
    return text.ended;
  }
  if (session.state === "working") {
    return text.working;
  }
  return session.state === "finished" ? text.finished : null;
}

export interface TerminalPanelProps extends ModuleViewProps {
  readonly store: SessionStore;
}

export function TerminalPanel({ store, invoke, channel, locale, summoned }: TerminalPanelProps) {
  const text = TEXT[locale];
  const panelId = useId();
  const panel = useRef<HTMLDivElement>(null);
  const { sessions, active } = useSyncExternalStore(store.subscribe, store.get);
  const current = sessions.find((session) => session.key === active);
  const ids = sessions.map((session) => session.id).join(",");

  const open = useCallback(
    () => openSession(store, invoke, channel, text, panel.current),
    [store, invoke, channel, text],
  );

  useEffect(() => {
    if (!store.started) {
      store.started = true;
      open();
    }
  }, [store, open]);

  useEffect(() => {
    const element = panel.current;
    if (element === null) {
      return;
    }
    if (current === undefined) {
      element.replaceChildren();
      return;
    }
    if (element.firstElementChild !== current.host) {
      element.replaceChildren(current.host);
    }
    current.fit.fit();
  }, [current]);

  useEffect(() => {
    if (summoned > 0) {
      store.find(store.get().active)?.terminal.focus();
    }
  }, [store, summoned]);

  useEffect(() => {
    const element = panel.current;
    if (element === null) {
      return;
    }
    const observer = new ResizeObserver(() => store.find(store.get().active)?.fit.fit());
    observer.observe(element);
    return () => observer.disconnect();
  }, [store]);

  useEffect(() => {
    let mounted = true;
    const refresh = () =>
      invoke<SessionInfo[]>("list").then(
        (infos) => {
          for (const info of infos) {
            const session = store.get().sessions.find((each) => each.id === info.id);
            if (mounted && session !== undefined && session.state !== info.state) {
              store.update(session.key, { state: info.state });
            }
          }
        },
        () => undefined,
      );
    if (ids !== "") {
      void refresh();
    }
    const timer = setInterval(() => void refresh(), POLL_MS);
    return () => {
      mounted = false;
      clearInterval(timer);
    };
  }, [invoke, store, ids]);

  const empty = sessions.length === 0;
  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3">
      <div className="flex items-center gap-2">
        <div
          role="tablist"
          aria-label={text.title}
          className="flex min-w-0 flex-1 gap-2 overflow-x-auto"
        >
          {sessions.map((session) => {
            const selected = session.key === active;
            const note = badge(session, text);
            return (
              <button
                key={session.key}
                type="button"
                role="tab"
                aria-selected={selected}
                aria-controls={panelId}
                onClick={() => store.set({ ...store.get(), active: session.key })}
                className={cx(
                  "flex h-9 shrink-0 cursor-pointer items-center gap-2 rounded-pill border-2 px-4 font-display font-semibold text-body uppercase",
                  selected
                    ? "border-accent bg-accent text-on-accent"
                    : "border-line bg-transparent text-text hover:border-text",
                )}
              >
                <span>{text.session(session.key)}</span>
                {note === null ? null : (
                  <Label tone={selected ? "onAccent" : "muted"}>{note}</Label>
                )}
              </button>
            );
          })}
        </div>
        <Button kind="primary" aria-label={text.newLabel} onClick={open}>
          {text.newSession}
        </Button>
        <Button
          kind="outline"
          aria-label={text.closeLabel}
          disabled={active === null}
          onClick={() => {
            if (active !== null) {
              closeSession(store, invoke, active);
            }
          }}
        >
          {text.close}
        </Button>
      </div>
      {empty ? <Label>{text.empty}</Label> : null}
      <div
        id={panelId}
        ref={panel}
        role="tabpanel"
        hidden={empty}
        className="min-h-0 flex-1 overflow-hidden rounded-base border-2 border-line bg-bg p-2"
      />
    </div>
  );
}

const sessions = new SessionStore();

export default function TerminalView(props: ModuleViewProps) {
  return <TerminalPanel store={sessions} {...props} />;
}
