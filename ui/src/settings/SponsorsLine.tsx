import { cx, FOCUS_RING } from "@tidelog-cadence/ui-kit";

export function SponsorsLine({
  text,
  url,
  onOpen,
}: {
  readonly text: string;
  readonly url: string;
  readonly onOpen: () => void;
}) {
  return (
    <>
      <p className="m-0 text-text-soft">{text}</p>
      <button
        type="button"
        onClick={() => onOpen()}
        className={cx(
          "w-fit cursor-pointer font-mono text-label tabular-nums text-accent-text underline underline-offset-4",
          FOCUS_RING,
        )}
      >
        {url}
      </button>
    </>
  );
}
