import type { AppInfo, SystemInfo } from "../api";
import { useI18n } from "../language";
import { IconAlert } from "./Icons";
import { BrandLockup } from "./Logo";

interface AboutViewProps {
  appInfo: AppInfo | null;
  system: SystemInfo;
}

export function AboutView({ appInfo, system }: AboutViewProps) {
  const { t } = useI18n();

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
