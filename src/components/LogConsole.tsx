import { useEffect, useRef } from "react";

import { formatTime } from "../format";
import { useI18n } from "../language";
import { IconTerminal, IconClose } from "./Icons";

export interface LogEntry {
  id: number;
  level: string;
  message: string;
  time: Date;
}

interface LogConsoleProps {
  entries: LogEntry[];
  onClear: () => void;
}

export function LogConsole({ entries, onClear }: LogConsoleProps) {
  const { t } = useI18n();
  const bodyRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const body = bodyRef.current;
    if (body) {
      body.scrollTop = body.scrollHeight;
    }
  }, [entries]);

  return (
    <section className="log">
      <div className="log__head">
        <IconTerminal size={15} />
        <span className="log__title">{t("log.title")}</span>
        <span className="badge badge--muted" style={{ marginInlineStart: "auto" }}>
          {entries.length}
        </span>
        <button type="button" className="icon-button" onClick={onClear} title={t("log.clear")}>
          <IconClose size={15} />
        </button>
      </div>
      <div className="log__body" ref={bodyRef}>
        {entries.length === 0 ? (
          <span className="log__empty">{t("log.empty")}</span>
        ) : (
          entries.map((entry) => (
            <div key={entry.id} className={`log__line log__line--${entry.level}`}>
              <span className="log__time">{formatTime(entry.time)}</span>
              <span className="log__message">{entry.message}</span>
            </div>
          ))
        )}
      </div>
    </section>
  );
}
