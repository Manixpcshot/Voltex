import type { ReactNode } from "react";

import { LANGUAGES, type Language } from "../i18n";
import { useI18n } from "../language";
import { BrandLockup } from "./Logo";
import { IconHome, IconInfo, IconLayers, IconSliders, IconUser } from "./Icons";

export type Route = "home" | "versions" | "profiles" | "accounts" | "settings" | "about";

interface SidebarProps {
  route: Route;
  onNavigate: (route: Route) => void;
  language: Language;
  onChangeLanguage: (language: Language) => void;
  appVersion: string;
  installedCount: number;
}

export function Sidebar({
  route,
  onNavigate,
  language,
  onChangeLanguage,
  appVersion,
  installedCount,
}: SidebarProps) {
  const { t } = useI18n();

  const items: Array<{ route: Route; label: string; icon: ReactNode; badge?: string }> = [
    { route: "home", label: t("nav.home"), icon: <IconHome /> },
    {
      route: "versions",
      label: t("nav.versions"),
      icon: <IconLayers />,
      badge: installedCount > 0 ? String(installedCount) : undefined,
    },
    { route: "profiles", label: t("nav.profiles"), icon: <IconLayers /> },
    { route: "accounts", label: t("nav.accounts"), icon: <IconUser /> },
    { route: "settings", label: t("nav.settings"), icon: <IconSliders /> },
    { route: "about", label: t("nav.about"), icon: <IconInfo /> },
  ];

  return (
    <aside className="sidebar">
      <div className="sidebar__brand">
        <BrandLockup size={38} />
        <div className="sidebar__brand-text">
          <span className="sidebar__wordmark">Voltex</span>
          <span className="sidebar__tagline">{t("app.tagline")}</span>
        </div>
      </div>

      <div className="sidebar__section">{t("nav.section.play")}</div>
      {items.slice(0, 2).map((item) => (
        <button
          key={item.route}
          type="button"
          className={`nav-item${route === item.route ? " nav-item--active" : ""}`}
          onClick={() => onNavigate(item.route)}
        >
          <span className="nav-item__icon">{item.icon}</span>
          <span className="nav-item__label">{item.label}</span>
          {item.badge ? <span className="nav-item__badge">{item.badge}</span> : null}
        </button>
      ))}

      <div className="sidebar__section">{t("nav.section.launcher")}</div>
      {items.slice(2).map((item) => (
        <button
          key={item.route}
          type="button"
          className={`nav-item${route === item.route ? " nav-item--active" : ""}`}
          onClick={() => onNavigate(item.route)}
        >
          <span className="nav-item__icon">{item.icon}</span>
          <span className="nav-item__label">{item.label}</span>
        </button>
      ))}

      <div className="sidebar__footer">
        <div className="lang-switch" role="group" aria-label={t("settings.language")}>
          {LANGUAGES.map((entry) => (
            <button
              key={entry.code}
              type="button"
              aria-pressed={language === entry.code}
              title={entry.native}
              onClick={() => onChangeLanguage(entry.code)}
            >
              {entry.label}
            </button>
          ))}
        </div>
        <div className="sidebar__version">
          <span>v{appVersion}</span>
          <span>Phase 2</span>
        </div>
      </div>
    </aside>
  );
}
