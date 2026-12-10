import type { Locale, ModuleViewProps } from "@tidelog-cadence/module-api";
import { Button, Card, Label } from "@tidelog-cadence/ui-kit";
import { useId, useState } from "react";

const TEXT: Record<Locale, { name: string; greet: string; title: string }> = {
  en: { name: "Name", greet: "Greet", title: "Example module" },
  es: { name: "Nombre", greet: "Saludar", title: "Módulo de ejemplo" },
};

export default function Example({ invoke, locale }: ModuleViewProps) {
  const text = TEXT[locale];
  const inputId = useId();
  const [name, setName] = useState("");
  const [reply, setReply] = useState("");
  const greet = async () => setReply(await invoke<string>("greet", { name }));
  return (
    <Card title={text.title}>
      <label htmlFor={inputId}>
        <Label>{text.name}</Label>
      </label>
      <input
        id={inputId}
        value={name}
        onChange={(event) => setName(event.target.value)}
        className="h-11 rounded-base border-2 border-field bg-bg px-3 font-body text-body text-text"
      />
      <Button kind="primary" onClick={() => void greet()}>
        {text.greet}
      </Button>
      <output className="font-display text-title text-text">{reply}</output>
    </Card>
  );
}
