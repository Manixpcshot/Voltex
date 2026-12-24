import type { ProgressEvent, Settings, SystemInfo, VersionDetail, JavaInstallation } from "../api";
import type { AccountStore, InstalledVersion, VersionPlaytime, VersionsResponse } from "../api";
import { formatBytes, formatDate } from "../format";
import { useI18n } from "../language";
import { IconCoffee, IconFolder, IconMemory } from "./Icons";
import heroBackground from "../assets/hero-bg.jpg";
import { AccountPicker } from "./AccountPicker";
import { formatPlaytime, PlayTimer } from "./PlayTimer";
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
  onStop: () => void;
  gameStartedAt: number | null;
  playtime: VersionPlaytime | undefined;
  accounts: AccountStore | null;
  onActivateAccount: (id: string) => void;
  onOpenAccounts: () => void;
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
  onStop,
  gameStartedAt,
  playtime,
  accounts,
  onActivateAccount,
  onOpenAccounts,
}: HomeViewProps) {
  const { t, language } = useI18n();

  const current = installed.find((entry) => entry.id === selectedVersion);
  const isInstalled = Boolean(current?.hasClient);
  const java = javaList[0];
  const javaCompatible = java?.meetsRequirement ?? false;
  // The picker only lists versions that are actually on disk.
  const installedOptions = installed.filter((entry) => entry.hasClient);
  const selectValue = isInstalled ? selectedVersion : "";

  return (
    <>
      <section className="hero hero--photo">
        <img className="hero__bg" src={heroBackground} alt="" aria-hidden="true" />
        <div className="hero__shade" />
        <div className="hero__content">
          <div className="hero__chips">
            <span className="chip">Voltex</span>
            {java ? <span className="chip">Java {java.major}</span> : null}
            {detail ? <span className="chip">{t("versions.javaRequired", { major: detail.javaMajor })}</span> : null}
          </div>
          <h2 className="hero__title hero__title--big num">{selectedVersion || t("home.noVersion")}</h2>
          <div className="hero__chips">
            <span className={`chip ${isInstalled ? "chip--solid" : ""}`}>
              {isInstalled ? t("home.installed") : t("home.notInstalled")}
            </span>
            <span className="chip num">{t("home.plays", { count: playtime?.sessions ?? 0 })}</span>
            <span className="chip num">{formatPlaytime(playtime?.totalSeconds ?? 0, t)}</span>
          </div>
        </div>
      </section>

      <section className="play-bar card">
        <div className="play-bar__field">
          <span className="field__label">{t("home.selectVersion")}</span>
          <select
            className="select"
            value={selectValue}
            onChange={(event) => onSelectVersion(event.target.value)}
            disabled={installing || gameRunning || installedOptions.length === 0}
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
        </div>

        <div className="play-bar__field">
          <span className="field__label">{t("accounts.session")}</span>
          <AccountPicker
            store={accounts}
            disabled={gameRunning || installing}
            onActivate={onActivateAccount}
            onManage={onOpenAccounts}
          />
        </div>

        <div className="play-bar__action">
          {gameRunning ? (
            <>
              <PlayTimer startedAt={gameStartedAt} />
              <button type="button" className="play-bar__play play-bar__play--stop" onClick={onStop}>
                {t("home.stop")}
              </button>
            </>
          ) : (
            <button
              type="button"
              className={`play-bar__play${installing ? " play-bar__play--busy" : ""}`}
              onClick={isInstalled ? onPlay : onInstall}
              disabled={installing || !selectedVersion || (isInstalled && !accounts?.activeId)}
              title={isInstalled && !accounts?.activeId ? t("home.needAccount") : undefined}
            >
              {installing ? t("home.installing") : isInstalled ? t("home.play") : t("home.install")}
            </button>
          )}
        </div>
      </section>

      <p className="hero__hint">{t("home.launchHint")}</p>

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
