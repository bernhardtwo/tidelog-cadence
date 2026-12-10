import type { Locale } from "@tidelog-cadence/module-api";
import { Button, Card, Label } from "@tidelog-cadence/ui-kit";
import { translate } from "../i18n.ts";
import type { ModuleInfo, SettingSpec, SettingValue } from "../shell/backend.ts";
import { coerceSetting } from "./settingValue.ts";

export interface ModulesSectionProps {
  readonly locale: Locale;
  readonly modules: readonly ModuleInfo[];
  readonly onToggle: (id: string, enabled: boolean) => void;
  readonly onSetting: (id: string, key: string, value: SettingValue) => void;
}

const FIELD =
  "h-11 rounded-base border-2 border-field bg-bg px-3 font-body text-body text-text outline-none focus-visible:outline-3 focus-visible:outline-focus";

function SettingField({
  module,
  spec,
  onSetting,
}: {
  readonly module: ModuleInfo;
  readonly spec: SettingSpec;
  readonly onSetting: ModulesSectionProps["onSetting"];
}) {
  const id = `${module.id}-${spec.key}`;
  const current = module.values[spec.key] ?? spec.default;
  const commit = (input: string | boolean) => {
    const value = coerceSetting(spec, input);
    if (value !== undefined) {
      onSetting(module.id, spec.key, value);
    }
  };
  return (
    <div className="flex items-center gap-4">
      <label htmlFor={id} className="w-24">
        <Label>{spec.label}</Label>
      </label>
      {spec.kind === "toggle" ? (
        <input
          id={id}
          type="checkbox"
          checked={current === true}
          onChange={(event) => commit(event.target.checked)}
          className="size-5 accent-accent"
        />
      ) : spec.kind === "choice" ? (
        <select
          id={id}
          value={String(current)}
          onChange={(event) => commit(event.target.value)}
          className={FIELD}
        >
          {spec.options.map((option) => (
            <option key={option} value={option}>
              {option}
            </option>
          ))}
        </select>
      ) : (
        <input
          id={id}
          defaultValue={String(current)}
          inputMode={spec.kind === "number" ? "numeric" : "text"}
          onBlur={(event) => commit(event.target.value)}
          className={FIELD}
        />
      )}
    </div>
  );
}

export function ModulesSection({ locale, modules, onToggle, onSetting }: ModulesSectionProps) {
  return (
    <Card title={translate(locale, "modules")}>
      <p className="m-0 text-text-soft">{translate(locale, "modulesHint")}</p>
      <ul className="m-0 flex list-none flex-col gap-3 p-0">
        {modules.map((module) => (
          <li key={module.id} className="flex flex-col gap-3 rounded-base bg-surface-muted p-4">
            <div className="flex items-center gap-4">
              <span className="font-display font-bold text-heading uppercase tracking-display">
                {module.title}
              </span>
              <span className="font-mono text-caption tabular-nums text-text-muted">
                {translate(locale, "moduleBy", {
                  version: module.version,
                  author: module.author,
                  license: module.license,
                })}
              </span>
              <Button
                className="ml-auto"
                kind={module.enabled ? "primary" : "outline"}
                aria-pressed={module.enabled}
                onClick={() => onToggle(module.id, !module.enabled)}
              >
                {translate(locale, module.enabled ? "moduleEnabled" : "moduleDisabled")}
              </Button>
            </div>
            <Label>
              {module.network.length === 0
                ? translate(locale, "moduleNoNetwork")
                : translate(locale, "moduleNetwork", { hosts: module.network.join(", ") })}
            </Label>
            {module.settings.map((spec) => (
              <SettingField key={spec.key} module={module} spec={spec} onSetting={onSetting} />
            ))}
          </li>
        ))}
      </ul>
    </Card>
  );
}
