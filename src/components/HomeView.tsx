import type { ProgressEvent, Settings, SystemInfo, VersionDetail, JavaInstallation } from "../api";
import type { InstalledVersion, VersionsResponse } from "../api";
import { formatBytes, formatDate } from "../format";
import { useI18n } from "../language";
import { IconCoffee, IconFolder, IconMemory } from "./Icons";
import { Logo } from "./Logo";
import { ProgressCard } from "./ProgressCard";

interface HomeViewProps {
  settings: Settings;
  system: SystemInfo;
  versions: VersionsResponse | null;
  installed: InstalledVersion[];
  selectedVersion: string;
  onSelectVersion: (version: string) => void;
  detail: VersionDetail | null;
  javaList: JavaInstallation[];
  installing: boolean;
  cancelling: boolean;
  progress: ProgressEvent | null;
  onInstall: () => void;
  onPlay: () => void;
  gameRunning: boolean;
  onCancel: () => void;
  onOpenFolder: () => void;
}

export function HomeView({
  settings,
  system,
  installed,
  selectedVersion,
  onSelectVersion,
  detail,
  javaList,
  installing,
  cancelling,
  progress,
  onInstall,
  onPlay,
  gameRunning,
  onCancel,
  onOpenFolder,
}: HomeViewProps) {
  const { t, language } = useI18n();

  const current = installed.find((entry) => entry.id === selectedVersion);
  const isInstalled = Boolean(current?.hasClient);
  const java = javaList[0];
  const javaCompatible = java?.meetsRequirement ?? false;
  // The picker only lists versions that are actually on disk.
  const installedOptions = installed.filter((entry) => entry.hasClient);
  const selectValue = isInstalled ? selectedVersion : "";

  const buttonLabel = installing
    ? t("home.installing")
    : gameRunning
      ? t("home.running")
      : isInstalled
        ? t("home.play")
        : t("home.install");

  return (
    <>
      <section className="hero">
        <div className="hero__grain" />
        <div className="hero__content">
          <span className="eyebrow">{t("home.greeting")}</span>
          <h2 className="hero__title">{t("home.headline")}</h2>
          <p className="hero__subtitle">{t("home.subtitle")}</p>

          <div className="hero__actions">
            <button
              type="button"
              className={`play-button${installing ? " play-button--busy" : ""}`}
              onClick={isInstalled ? onPlay : onInstall}
              disabled={installing || gameRunning || !selectedVersion}
            >
              <span className="play-button__label">
                {buttonLabel}
                <span className="play-button__sub">
                  {installing && progress ? `${progress.overall.toFixed(0)}%` : selectedVersion}
                </span>
              </span>
            </button>

            <div style={{ display: "flex", flexDirection: "column", gap: 6, minWidth: 210 }}>
              <span className="field__label">{t("home.selectVersion")}</span>
              <select
                className="select"
                value={selectValue}
                onChange={(event) => onSelectVersion(event.target.value)}
                disabled={installing || installedOptions.length === 0}
              >
                {installedOptions.length === 0 ? (
                  <option value="">{t("home.noInstalled")}</option>
                ) : (
                  <>
                    {!isInstalled ? <option value="">{t("home.pickInstalled")}</option> : null}
                    {installedOptions.map((entry) => (
                      <option key={entry.id} value={entry.id}>
                        {entry.id}
                      </option>
                    ))}
                  </>
                )}
              </select>
              <span className="field__hint">
                {detail ? `${t("versions.releaseDate")}: ${formatDate(detail.releaseTime, language)}` : "—"}
              </span>
            </div>
          </div>

          <p className="hero__hint">{t("home.launchHint")}</p>
        </div>

        <div className="hero__mark">
          <Logo size={188} id="hero" />
        </div>
      </section>

      {progress ? (
        <ProgressCard progress={progress} cancelling={cancelling} onCancel={onCancel} />
      ) : null}

      <div className="stat-row">
        <div className="stat">
          <span className="stat__icon">
            <IconMemory size={19} />
          </span>
          <div className="stat__body">
            <span className="stat__label">{t("home.version")}</span>
            <span className="stat__value num">{selectedVersion || "—"}</span>
            <span className="stat__hint">
              {isInstalled ? t("home.installed") : t("home.notInstalled")}
            </span>
          </div>
        </div>

        <div className="stat">
          <span className="stat__icon">
            <IconCoffee size={19} />
          </span>
          <div className="stat__body">
            <span className="stat__label">{t("home.java")}</span>
            <span className="stat__value num">
              {java ? `Java ${java.major}` : t("settings.javaNone").split(".")[0]}
            </span>
            <span className="stat__hint">
              {java
                ? `${java.vendor} · ${javaCompatible ? t("settings.javaCompatible") : t("settings.javaIncompatible")}`
                : t("versions.javaRequired", { major: detail?.javaMajor ?? 21 })}
            </span>
          </div>
        </div>

        <div className="stat">
          <span className="stat__icon">
            <IconMemory size={19} />
          </span>
          <div className="stat__body">
            <span className="stat__label">{t("home.memory")}</span>
            <span className="stat__value num">
              {settings.ramMinMb}–{settings.ramMaxMb} MB
            </span>
            <span className="stat__hint num">
              {t("home.memoryHint", { used: settings.ramMaxMb, total: system.totalMemoryMb })}
            </span>
          </div>
        </div>

        <div className="stat">
          <span className="stat__icon">
            <IconFolder size={19} />
          </span>
          <div className="stat__body">
            <span className="stat__label">{t("home.gameDir")}</span>
            <span className="stat__value" title={settings.gameDir}>
              {settings.gameDir.split(/[\\/]/).filter(Boolean).slice(-1)[0] || "—"}
            </span>
            <button
              type="button"
              className="button button--ghost button--sm"
              style={{ paddingInline: 0, justifyContent: "flex-start" }}
              onClick={onOpenFolder}
            >
              {t("home.openFolder")}
            </button>
          </div>
        </div>
      </div>

      {!progress ? (
        <section className="card">
          <div className="card__head">
            <span className="card__title">{t("home.quickStats")}</span>
            {detail ? (
              <span className="badge badge--accent">
                {t("versions.javaRequired", { major: detail.javaMajor })}
              </span>
            ) : null}
          </div>
          <div className="stat-row">
            <div className="stat">
              <div className="stat__body">
                <span className="stat__label">{t("versions.filter.release")}</span>
                <span className="stat__value">
                  {formatDate(detail?.releaseTime ?? "", language)}
                </span>
              </div>
            </div>
            <div className="stat">
              <div className="stat__body">
                <span className="stat__label">Libraries</span>
                <span className="stat__value">{detail?.libraryCount ?? "—"}</span>
              </div>
            </div>
            <div className="stat">
              <div className="stat__body">
                <span className="stat__label">Assets</span>
                <span className="stat__value">
                  {detail ? formatBytes(detail.assetSize, language) : "—"}
                </span>
              </div>
            </div>
            <div className="stat">
              <div className="stat__body">
                <span className="stat__label">Client jar</span>
                <span className="stat__value">
                  {detail ? formatBytes(detail.clientSize, language) : "—"}
                </span>
              </div>
            </div>
          </div>
        </section>
      ) : null}
    </>
  );
}
