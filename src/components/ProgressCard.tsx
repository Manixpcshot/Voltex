import type { ProgressEvent } from "../api";
import { formatBytes } from "../format";
import { useI18n } from "../language";
import type { TranslationKey } from "../i18n";
import { IconStop } from "./Icons";

const STAGE_ORDER = [
  "manifest",
  "version",
  "client",
  "libraries",
  "asset_index",
  "assets",
  "loader",
  "mods",
];

const stageLabelKey = (stage: string): TranslationKey =>
  `progress.stage.${stage}` as TranslationKey;

interface ProgressCardProps {
  progress: ProgressEvent;
  cancelling: boolean;
  onCancel: () => void;
}

export function ProgressCard({ progress, cancelling, onCancel }: ProgressCardProps) {
  const { t, language } = useI18n();
  const percent = Math.max(0, Math.min(100, progress.overall));
  const activeIndex = STAGE_ORDER.indexOf(progress.stage);

  return (
    <section className="card progress-card" aria-live="polite">
      <div className="progress-card__top">
        <span className="progress-card__percent">{percent.toFixed(percent >= 99.95 ? 0 : 1)}%</span>
        <span className="progress-card__stage">{t(stageLabelKey(progress.stage))}</span>
        {progress.total > 0 ? (
          <span className="progress-card__meta num">
            {t("progress.files", {
              done: progress.done.toLocaleString(language === "fa" ? "fa-IR" : "en-US"),
              total: progress.total.toLocaleString(language === "fa" ? "fa-IR" : "en-US"),
            })}
          </span>
        ) : null}
        <button
          type="button"
          className="button button--sm button--danger"
          style={{ marginInlineStart: "auto" }}
          onClick={onCancel}
        >
          <IconStop size={14} />
          {cancelling ? t("progress.cancelling") : t("progress.cancel")}
        </button>
      </div>

      <div className="progress-track">
        <div className="progress-track__fill" style={{ width: `${percent}%` }} />
      </div>

      <div className="progress-stages">
        {STAGE_ORDER.map((stage, index) => {
          const state =
            index < activeIndex || progress.finished
              ? "done"
              : index === activeIndex
                ? "active"
                : "pending";
          return (
            <span key={stage} className={`progress-stage progress-stage--${state}`}>
              {t(stageLabelKey(stage))}
            </span>
          );
        })}
      </div>

      <div className="progress-card__label num">
        {progress.label || "—"} · {t("progress.downloaded", { size: formatBytes(progress.bytesDone, language) })}
      </div>
    </section>
  );
}
