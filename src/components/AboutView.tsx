import type { AppInfo, SystemInfo, UpdateInfo, UpdateProgress } from "../api";
import { useI18n } from "../language";
import { IconAlert, IconDownload, IconRefresh } from "./Icons";
import { BrandLockup } from "./Logo";

interface AboutViewProps {
  appInfo: AppInfo | null;
  system: SystemInfo;
  update: UpdateInfo | null;
  updateChecking: boolean;
  updateBusy: boolean;
  updateProgress: UpdateProgress | null;
  updateError: string | null;
  onCheckUpdate: () => void;
  onInstallUpdate: () => void;
  onOpenRelease: () => void;
}

export function AboutView({
  appInfo,
  system,
  update,
  updateChecking,
  updateBusy,
  updateProgress,
  updateError,
  onCheckUpdate,
  onInstallUpdate,
  onOpenRelease,
}: AboutViewProps) {
  const { t } = useI18n();

  let updateText: string | null = null;
  if (updateChecking) updateText = t("update.checking");
  else if (updateError) updateText = `${t("update.error")}: ${updateError}`;
  else if (update?.available) updateText = t("update.available", { version: update.latestVersion });
  else if (update) updateText = t("update.upToDate");

  const percent = Math.round(updateProgress?.percent ?? 0);

  return (
    <>
      <section className="hero" style={{ padding: "26px 28px" }}>
        <div className="hero__content">
          <span className="eyebrow">Voltex Launcher</span>
          <h2 className="hero__title">{t("about.title")}</h2>
          <p className="hero__subtitle">{t("about.subtitle")}</p>
        </div>
        <div className="hero__mark">
          <BrandLockup size={116} />
        </div>
      </section>

      <section className="card">
        <div className="about-grid about-grid--two">
          <div className="about-tile">
            <span className="about-tile__label">{t("about.version")}</span>
            <span className="about-tile__value">{appInfo?.version ?? system.appVersion}</span>
          </div>
          <div className="about-tile">
            <span className="about-tile__label">{t("about.phase")}</span>
            <span className="about-tile__value">{t("about.phaseValue")}</span>
          </div>
          <div className="about-tile">
            <span className="about-tile__label">{t("about.builtWith")}</span>
            <span className="about-tile__value">Tauri 2 · Rust · React · TypeScript</span>
          </div>
          <div className="about-tile">
            <span className="about-tile__label">{t("about.license")}</span>
            <span className="about-tile__value">MIT</span>
          </div>
        </div>
      </section>

      <section className="card">
        <div className="card__head">
          <span className="card__title">{t("update.title")}</span>
        </div>
        <p className="card__hint">
          {t("update.current", { version: update?.currentVersion ?? appInfo?.version ?? "" })}
        </p>
        {updateText ? <p className="card__hint">{updateText}</p> : null}
        {update?.available && !update.canSelfInstall ? (
          <p className="card__hint">{t("update.portable")}</p>
        ) : null}
        {updateBusy && updateProgress ? (
          <div className="update-bar" aria-label={t("update.downloading", { percent })}>
            <div className="update-bar__fill" style={{ width: `${percent}%` }} />
          </div>
        ) : null}
        <div className="toolbar">
          <button type="button" className="button button--sm" onClick={onCheckUpdate} disabled={updateChecking || updateBusy}>
            {updateChecking ? <span className="spinner" /> : <IconRefresh size={14} />}
            {t("update.check")}
          </button>
          {update?.available && update.canSelfInstall ? (
            <button type="button" className="button button--sm button--primary" onClick={onInstallUpdate} disabled={updateBusy}>
              <IconDownload size={14} />
              {t("update.install")}
            </button>
          ) : null}
          {update?.available ? (
            <button type="button" className="button button--sm" onClick={onOpenRelease}>
              {t("update.openRelease")}
            </button>
          ) : null}
        </div>
      </section>

      <section className="card">
        <div className="card__head">
          <span className="card__title">{t("about.brand")}</span>
        </div>
        <p className="card__hint">{t("about.brandBody")}</p>
        <div className="field">
          <p className="card__hint">{t("about.credits")}</p>
        </div>
        <div className="toolbar">
          <span className="badge badge--primary">#7C3AED</span>
          <span className="badge badge--accent">#22D3EE</span>
          <span className="badge badge--muted">Space Grotesk</span>
          <span className="badge badge--muted">Inter</span>
          <span className="badge badge--muted">Vazirmatn</span>
        </div>
      </section>

      <div className="disclaimer">
        <IconAlert size={20} />
        <span>{t("about.disclaimer")}</span>
      </div>
    </>
  );
}
