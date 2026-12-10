export type InvokeArgs = Record<string, unknown>;

export type RawInvoke = (command: string, args?: InvokeArgs) => Promise<unknown>;

export type ModuleInvoke = <T>(command: string, args?: InvokeArgs) => Promise<T>;

export type Locale = "en" | "es";

export interface ModuleChannel {
  toJSON(): string;
}

export type ModuleChannelFactory = <T>(onMessage: (message: T) => void) => ModuleChannel;

export interface ModuleViewProps {
  readonly invoke: ModuleInvoke;
  readonly channel: ModuleChannelFactory;
  readonly locale: Locale;
  readonly summoned: number;
}

const COMMAND = /^[a-z][a-z0-9_]*$/;

export function scopedInvoke(id: string, raw: RawInvoke): ModuleInvoke {
  return async <T>(command: string, args?: InvokeArgs): Promise<T> => {
    if (!COMMAND.test(command)) {
      throw new Error(`invalid command ${command}`);
    }
    return (await raw(`plugin:${id}|${command}`, args)) as T;
  };
}
