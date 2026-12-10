import type { Locale } from "@tidelog-cadence/module-api";

const DAY = 86_400;

const MONTHS: Record<Locale, (count: number) => string> = {
  en: () => "mo",
  es: (count) => (count === 1 ? "mes" : "meses"),
};

export function formatInterval(seconds: number, locale: Locale): string {
  if (seconds < 3600) {
    return `${Math.max(1, Math.floor(seconds / 60))} min`;
  }
  if (seconds < DAY) {
    return `${Math.floor(seconds / 3600)} h`;
  }
  const days = Math.floor(seconds / DAY);
  if (days < 30) {
    return `${days} d`;
  }
  const months = Math.floor(days / 30);
  return `${months} ${MONTHS[locale](months)}`;
}
