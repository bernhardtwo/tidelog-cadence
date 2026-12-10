import type { ModuleViewProps } from "@tidelog-cadence/module-api";
import { useState } from "react";
import { Decks } from "./decks.tsx";
import { Review } from "./review.tsx";
import { TEXT } from "./text.ts";

type Screen =
  | { readonly kind: "decks" }
  | { readonly kind: "review"; readonly deck: string | null };

export default function Study({ invoke, locale }: ModuleViewProps) {
  const text = TEXT[locale];
  const [screen, setScreen] = useState<Screen>({ kind: "decks" });
  if (screen.kind === "review") {
    return (
      <Review
        invoke={invoke}
        text={text}
        locale={locale}
        deck={screen.deck}
        onBack={() => setScreen({ kind: "decks" })}
      />
    );
  }
  return (
    <Decks invoke={invoke} text={text} onStudy={(deck) => setScreen({ kind: "review", deck })} />
  );
}
