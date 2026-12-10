import type { Locale } from "@tidelog-cadence/module-api";
import { PRESETS, type Preset, SCHEMES, type Scheme } from "@tidelog-cadence/tokens";
import { Card, cx, FOCUS_RING, Label } from "@tidelog-cadence/ui-kit";
import { ChoiceField, NumberField, ToggleField } from "../forms/fields.tsx";
import { type LanguageSetting, type MessageKey, translate } from "../i18n.ts";
import type { ModuleInfo, SettingValue } from "../shell/backend.ts";
import { presetAccent } from "./appearance.ts";
import { ModulesSection } from "./ModulesSection.tsx";
import type { AppInfo, AppSettings } from "./model.ts";

export interface SettingsScreenProps {
  readonly locale: Locale;
  readonly settings: AppSettings;
  readonly info: AppInfo;
  readonly modules: readonly ModuleInfo[];
  readonly launchAtLogin: boolean;
  readonly onLaunchAtLogin: (enabled: boolean) => void;
  readonly onChange: (settings: AppSettings) => void;
  readonly onToggleModule: (id: string, enabled: boolean) => void;
  readonly onModuleSetting: (id: string, key: string, value: SettingValue) => void;
}

const PRESET_LABEL: Record<Preset, MessageKey> = {
  water: "presetWater",
  foam: "presetFoam",
  lime: "presetLime",
  amber: "presetAmber",
  indigo: "presetIndigo",
};

const SCHEME_LABEL: Record<Scheme, MessageKey> = { dark: "dark", light: "light" };

export function SettingsScreen({
  locale,
  settings,
  info,
  modules,
  launchAtLogin,
  onLaunchAtLogin,
  onChange,
  onToggleModule,
  onModuleSetting,
}: SettingsScreenProps) {
  const t = (key: MessageKey, values?: Record<string, string | number>) =>
    translate(locale, key, values);
  const set = (change: Partial<AppSettings>) => onChange({ ...settings, ...change });
  const appearance = settings.appearance;
  const presets = Object.keys(PRESETS) as Preset[];
  return (
    <div className="grid min-h-0 flex-1 grid-cols-2 content-start gap-4 overflow-y-auto">
      <Card title={t("appearance")}>
        <Label tone="soft">{t("accent")}</Label>
        <div className="flex flex-wrap gap-3">
          {presets.map((preset) => {
            const active = appearance.accent.preset === preset;
            return (
              <button
                key={preset}
                type="button"
                aria-pressed={active}
                onClick={() => set({ appearance: { ...appearance, accent: presetAccent(preset) } })}
                className={cx(
                  "flex h-11 cursor-pointer items-center gap-2 rounded-pill border-2 pr-4 pl-1 font-body font-semibold text-label uppercase tracking-label transition-colors",
                  FOCUS_RING,
                  active ? "border-text text-text" : "border-line text-text-soft",
                )}
              >
                <span
                  className="size-8 rounded-pill"
                  style={{ backgroundColor: PRESETS[preset] }}
                />
                {t(PRESET_LABEL[preset])}
              </button>
            );
          })}
        </div>
        <p className="m-0 text-text-soft">{t("accentHint")}</p>
        <div className="flex h-16 items-center justify-between rounded-base bg-accent px-6 text-on-accent">
          <span className="font-display font-bold text-title uppercase tracking-display">Work</span>
          <span className="font-mono tabular-nums text-on-accent-muted">09:00 - 12:30</span>
        </div>
        <ChoiceField
          label={t("scheme")}
          value={appearance.scheme}
          options={SCHEMES.map((scheme) => ({ value: scheme, label: t(SCHEME_LABEL[scheme]) }))}
          onChange={(scheme) => set({ appearance: { ...appearance, scheme } })}
        />
      </Card>
      <Card title={t("general")}>
        <ChoiceField<LanguageSetting>
          label={t("language")}
          value={settings.language}
          options={[
            { value: "system", label: t("systemLanguage") },
            { value: "en", label: "English" },
            { value: "es", label: "Español" },
          ]}
          onChange={(language) => set({ language })}
        />
        <ToggleField
          label={t("startMinimized")}
          checked={settings.startMinimized}
          onChange={(startMinimized) => set({ startMinimized })}
        />
        <ToggleField
          label={t("launchAtLogin")}
          checked={launchAtLogin}
          onChange={onLaunchAtLogin}
        />
      </Card>
      <Card title={t("alarms")}>
        <ChoiceField
          label={t("sound")}
          value={settings.sound}
          options={[
            { value: "default", label: t("soundDefault") },
            { value: "soft", label: t("soundSoft") },
            { value: "silent", label: t("soundSilent") },
          ]}
          onChange={(sound) => set({ sound })}
        />
        <NumberField
          label={t("maxSnoozes")}
          value={settings.maxSnoozes}
          min={0}
          max={20}
          onCommit={(maxSnoozes) => set({ maxSnoozes })}
        />
        <ToggleField
          label={t("warnFit")}
          checked={settings.warnDayNoLongerFits}
          onChange={(warnDayNoLongerFits) => set({ warnDayNoLongerFits })}
        />
      </Card>
      <Card title={t("pushups")}>
        <NumberField
          label={t("defaultReps")}
          value={settings.defaultReps}
          min={1}
          max={500}
          onCommit={(defaultReps) => set({ defaultReps })}
        />
      </Card>
      <div className="col-span-2">
        <ModulesSection
          locale={locale}
          modules={modules}
          onToggle={onToggleModule}
          onSetting={onModuleSetting}
        />
      </div>
      <div className="col-span-2">
        <Card title={t("about")}>
          <p className="m-0 text-text">{t("aboutText", { version: info.version })}</p>
          <p className="m-0 text-text-soft">{t("sponsors")}</p>
          {info.sponsorsUrl === null ? null : (
            <span className="font-mono text-label tabular-nums text-accent-text">
              {info.sponsorsUrl}
            </span>
          )}
        </Card>
      </div>
    </div>
  );
}
