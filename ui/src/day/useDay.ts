import { useCallback, useEffect, useState } from "react";
import { act, type DayAction, getDay } from "./backend.ts";
import type { DayView } from "./view.ts";

export function useDay(): [DayView | null, (action: DayAction) => void] {
  const [day, setDay] = useState<DayView | null>(null);
  useEffect(() => {
    let live = true;
    const refresh = () => {
      void getDay().then((next) => {
        if (live) {
          setDay(next);
        }
      });
    };
    refresh();
    const timer = window.setInterval(refresh, 1000);
    return () => {
      live = false;
      window.clearInterval(timer);
    };
  }, []);
  const dispatch = useCallback((action: DayAction) => {
    void act(action).then(setDay);
  }, []);
  return [day, dispatch];
}
