import { useEffect, useState } from "react";

import type { TranslationKey } from "../i18n";
import { useI18n } from "../language";

/** `hh:mm:ss` clock since `startedAt` (unix seconds). Display only; Rust owns the real timing. */
export function formatClock(totalSeconds: number): string {
  const safe = Math.max(0, Math.floor(totalSeconds));
  const hours = Math.floor(safe / 3600);
  const minutes = Math.floor((safe % 3600) / 60);
  const seconds = safe % 60;
  const pad = (value: number) => String(value).padStart(2, "0");
  return `${pad(hours)}:${pad(minutes)}:${pad(seconds)}`;
}

/** "3h 23m" / "45m" style total for stats. */
export function formatPlaytime(totalSeconds: number, t: (key: TranslationKey, values?: Record<string, string | number>) => string): string {
  const minutes = Math.floor(totalSeconds / 60);
  const hours = Math.floor(minutes / 60);
  if (hours === 0) return t("home.minutes", { value: minutes % 60 });
  return `${t("home.hours", { value: hours })} ${t("home.minutes", { value: minutes % 60 })}`;
}

export function PlayTimer({ startedAt }: { startedAt: number | null }) {
  const { t } = useI18n();
  const [now, setNow] = useState(() => Math.floor(Date.now() / 1000));
  useEffect(() => {
    const id = window.setInterval(() => setNow(Math.floor(Date.now() / 1000)), 1000);
    return () => window.clearInterval(id);
  }, []);
  const elapsed = startedAt ? now - startedAt : 0;
  return (
    <span className="play-bar__timer num">
      {t("home.running")} · {formatClock(elapsed)}
    </span>
  );
}
