import type { ModuleViewProps } from "@tidelog-cadence/module-api";
import { useEffect, useMemo, useState } from "react";
import type { Mode, Preferences } from "./api.ts";
import { Decks } from "./decks.tsx";
import { Session } from "./session.tsx";
import { speaker } from "./speech.ts";
import { TEXT } from "./text.ts";

type Screen =
  | { readonly kind: "decks" }
  | { readonly kind: "session"; readonly deck: string | null; readonly mode: Mode };

export default function French({ invoke, locale }: ModuleViewProps) {
  const text = TEXT[locale];
  const [screen, setScreen] = useState<Screen>({ kind: "decks" });
  const [preferences, setPreferences] = useState<Preferences | null>(null);
  const [failure, setFailure] = useState("");
  useEffect(() => {
    invoke<Preferences>("preferences").then(setPreferences, (error: unknown) =>
      setFailure(String(error)),
    );
  }, [invoke]);
  const variant = preferences?.variant ?? "fr-FR";
  const voice = useMemo(() => speaker(variant), [variant]);
  if (screen.kind === "session" && preferences !== null) {
    return (
      <Session
        invoke={invoke}
        text={text}
        locale={locale}
        deck={screen.deck}
        mode={screen.mode}
        preferences={preferences}
        speaker={voice}
        onBack={() => setScreen({ kind: "decks" })}
      />
    );
  }
  return (
    <>
      <Decks
        invoke={invoke}
        text={text}
        onStart={(deck, mode) => setScreen({ kind: "session", deck, mode })}
      />
      {failure === "" ? null : <p className="m-0 font-body text-body text-alert">{failure}</p>}
    </>
  );
}
