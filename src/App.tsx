import { useCallback, useEffect, useRef, useState } from "react";

import { installSmoothScroll } from "./smoothScroll";
import {
  api,
  isBrowserPreview,
  onLog,
  onGameState,
  onProgress,
  type AccountStore,
  type ExclusiveVersion,
  type PlaytimeMap,
  type AppInfo,
  type InstalledVersion,
  type JavaInstallation,
  type ProfileStore,
  type Profile,
  type ProfileLoader,
  type ProgressEvent,
  type Settings,
  type SystemInfo,
  type VersionDetail,
  type UpdateInfo,
  type UpdateProgress,
  type VersionsResponse,
  onUpdateProgress,
} from "./api";
import { AboutView } from "./components/AboutView";
import { AccountsView } from "./components/AccountsView";
import { HomeView } from "./components/HomeView";
import { ProfilesView } from "./components/ProfilesView";
import { SplashScreen } from "./components/SplashScreen";
import { IconAlert, IconClose, IconFolder, IconRefresh } from "./components/Icons";
import { LogConsole, type LogEntry } from "./components/LogConsole";
import { Logo } from "./components/Logo";
import { SettingsView } from "./components/SettingsView";
import { Sidebar, type Route } from "./components/Sidebar";
import { TopBar } from "./components/TopBar";
import { VersionsView } from "./components/VersionsView";
import { translate, type Language, type TranslationKey } from "./i18n";
import { LanguageProvider } from "./language";

interface Notice {
  id: number;
  tone: "ok" | "error";
  text: string;
}

export default function App() {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [system, setSystem] = useState<SystemInfo | null>(null);
  const [appInfo, setAppInfo] = useState<AppInfo | null>(null);
  const [versions, setVersions] = useState<VersionsResponse | null>(null);
  const [versionsError, setVersionsError] = useState<string | null>(null);
  const [update, setUpdate] = useState<UpdateInfo | null>(null);
  const [updateChecking, setUpdateChecking] = useState(false);
  const [updateBusy, setUpdateBusy] = useState(false);
  const [updateProgress, setUpdateProgress] = useState<UpdateProgress | null>(null);
  const [updateError, setUpdateError] = useState<string | null>(null);
  const autoUpdateStarted = useRef(false);
  const [gameRunning, setGameRunning] = useState(false);
  const [gameStartedAt, setGameStartedAt] = useState<number | null>(null);
  const [playtime, setPlaytime] = useState<PlaytimeMap>({});
  useEffect(() => {
    document.documentElement.dataset.theme = settings?.theme ?? "violet";
  }, [settings?.theme]);
  useEffect(() => installSmoothScroll(), []);
  useEffect(() => {
    document.documentElement.dataset.perf = settings?.uiPerformance ?? "full";
    document.documentElement.dataset.scroll = settings?.smoothScroll === false ? "auto" : "smooth";
  }, [settings?.uiPerformance, settings?.smoothScroll]);
  const [exclusive, setExclusive] = useState<ExclusiveVersion[]>([]);
  const [accounts, setAccounts] = useState<AccountStore | null>(null);
  const [accountBusy, setAccountBusy] = useState(false);
  const [profiles, setProfiles] = useState<ProfileStore | null>(null);
  const [profileBusy, setProfileBusy] = useState(false);
  const [installed, setInstalled] = useState<InstalledVersion[]>([]);
  const [detail, setDetail] = useState<VersionDetail | null>(null);
  const [javaList, setJavaList] = useState<JavaInstallation[]>([]);
  const [javaScanning, setJavaScanning] = useState(false);

  const [route, setRoute] = useState<Route>("home");
  const [selectedVersion, setSelectedVersion] = useState("");
  const [installing, setInstalling] = useState(false);
  const [cancelling, setCancelling] = useState(false);
  const [progress, setProgress] = useState<ProgressEvent | null>(null);
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [loadingVersions, setLoadingVersions] = useState(false);
  const [notice, setNotice] = useState<Notice | null>(null);
  const [fatal, setFatal] = useState<string | null>(null);

  const logCounter = useRef(0);
  const noticeCounter = useRef(0);

  const pushLog = useCallback((level: string, message: string) => {
    logCounter.current += 1;
    const entry: LogEntry = { id: logCounter.current, level, message, time: new Date() };
    setLogs((current) => [...current.slice(-249), entry]);
  }, []);

  const showNotice = useCallback((tone: "ok" | "error", text: string) => {
    noticeCounter.current += 1;
    setNotice({ id: noticeCounter.current, tone, text });
  }, []);

  const language: Language = settings?.language ?? "en";
  const t = useCallback(
    (key: TranslationKey, values?: Record<string, string | number>) =>
      translate(language, key, values),
    [language],
  );

  // ------------------------------------------------------------------ bootstrap
  useEffect(() => {
    let cancelled = false;
    (async () => {
      try {
        const [loadedSettings, loadedSystem, loadedInfo] = await Promise.all([
          api.getSettings(),
          api.getSystemInfo(),
          api.getAppInfo(),
        ]);
        if (cancelled) return;
        setSettings(loadedSettings);
        setSystem(loadedSystem);
        setAppInfo(loadedInfo);
        setSelectedVersion(loadedSettings.lastVersion ?? "");

        // A missing network connection must not lock the whole launcher: the
        // version list is retried from the UI, everything else keeps working.
        try {
          const loadedVersions = await api.listVersions();
          if (cancelled) return;
          setVersions(loadedVersions);
          setVersionsError(null);
          setSelectedVersion((current) => current || loadedVersions.latestRelease);
        } catch (error) {
          if (!cancelled) {
            setVersionsError(String(error));
            pushLog("error", String(error));
            showNotice("error", translate(loadedSettings.language, "common.error"));
          }
        }

        try {
          setAccounts(await api.listAccounts());
          setPlaytime(await api.getPlaytime());
          setExclusive(await api.listExclusiveVersions());
          setProfiles(await api.listProfiles());
        } catch (error) {
          if (!cancelled) pushLog("warn", String(error));
        }

        // Updates: the launcher checks GitHub on start. An installed build
        // updates itself and restarts; a portable build only gets a notice.
        if (!autoUpdateStarted.current) {
          autoUpdateStarted.current = true;
          try {
            const info = await api.checkForUpdate();
            if (cancelled) return;
            setUpdate(info);
            if (info.available && info.canSelfInstall) {
              showNotice("ok", translate(loadedSettings.language, "update.autoStart", { version: info.latestVersion }));
              setUpdateBusy(true);
              await api.installUpdate();
            } else if (info.available) {
              showNotice("ok", translate(loadedSettings.language, "update.available", { version: info.latestVersion }));
            }
          } catch (error) {
            if (!cancelled) {
              setUpdateBusy(false);
              pushLog("warn", String(error));
            }
          }
        }

        try {
          const loadedInstalled = await api.getInstalledVersions();
          if (!cancelled) setInstalled(loadedInstalled);
        } catch (error) {
          if (!cancelled) pushLog("warn", String(error));
        }
      } catch (error) {
        if (!cancelled) {
          setFatal(String(error));
        }
      }
    })();
    return () => {
      cancelled = true;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // -------------------------------------------------------------------- events
  useEffect(() => {
    let disposed = false;
    const cleanups: Array<() => void> = [];

    onProgress((payload) => {
      setProgress(payload);
      if (payload.finished) {
        setCancelling(false);
      }
    }).then((unlisten) => (disposed ? unlisten() : cleanups.push(unlisten)));

    onLog((payload) => pushLog(payload.level, payload.message)).then((unlisten) =>
      disposed ? unlisten() : cleanups.push(unlisten),
    );

    return () => {
      disposed = true;
      cleanups.forEach((fn) => fn());
    };
  }, [pushLog]);

  // Document direction / language for screen readers and CSS.
  useEffect(() => {
    document.documentElement.lang = language;
    document.documentElement.dir = language === "fa" ? "rtl" : "ltr";
  }, [language]);

  // Auto hide the toast.
  useEffect(() => {
    if (!notice) return;
    const timer = window.setTimeout(() => setNotice(null), 5200);
    return () => window.clearTimeout(timer);
  }, [notice]);

  // Version detail (Java requirement, sizes) for the selected version.
  useEffect(() => {
    if (!selectedVersion) return;
    let cancelled = false;
    api
      .getVersionDetail(selectedVersion)
      .then((value) => {
        if (!cancelled) setDetail(value);
      })
      .catch(() => {
        if (!cancelled) setDetail(null);
      });
    return () => {
      cancelled = true;
    };
  }, [selectedVersion]);

  const javaRequired = detail?.javaMajor ?? 21;

  const scanJava = useCallback(
    async (required: number) => {
      setJavaScanning(true);
      try {
        const list = await api.detectJava(required);
        setJavaList(list);
      } catch (error) {
        pushLog("error", String(error));
      } finally {
        setJavaScanning(false);
      }
    },
    [pushLog],
  );

  // Detect Java once the requirement of the selected version is known.
  useEffect(() => {
    if (!settings) return;
    void scanJava(javaRequired);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [javaRequired, settings?.javaPath]);

  // ------------------------------------------------------------------ actions
  const refreshInstalled = useCallback(async () => {
    try {
      const list = await api.getInstalledVersions();
      setInstalled(list);
    } catch (error) {
      pushLog("warn", String(error));
    }
  }, [pushLog]);

  const startInstall = useCallback(
    async (versionId?: string) => {
      const target = versionId ?? selectedVersion;
      if (!target || installing) return;
      setRoute("home");
      setInstalling(true);
      setCancelling(false);
      setProgress(null);
      pushLog("info", `Installing ${target}`);
      try {
        const report = await api.installVersion(target);
        pushLog(
          "success",
          `${report.versionId}: ${report.downloadedFiles} downloaded, ${report.skippedFiles} already up to date`,
        );
        showNotice("ok", `${report.versionId} · ${t("home.installed")}`);
        await refreshInstalled();
        // Keep the finished progress visible for a moment, then fall back to the
        // regular overview card.
        window.setTimeout(() => setProgress(null), 1800);
        try {
          setSettings(await api.getSettings());
        } catch {
          /* settings refresh is best effort */
        }
      } catch (error) {
        pushLog("error", String(error));
        showNotice("error", String(error));
        // Drop the progress card too; otherwise it stays on the last stage.
        setProgress(null);
      } finally {
        setInstalling(false);
        setCancelling(false);
      }
    },
    [installing, pushLog, refreshInstalled, selectedVersion, showNotice, t],
  );

  const cancelInstall = useCallback(async () => {
    setCancelling(true);
    try {
      await api.cancelInstall();
      pushLog("warn", "Cancelling the installation");
    } catch (error) {
      pushLog("error", String(error));
    }
  }, [pushLog]);

  const changeLanguage = useCallback(
    async (next: Language) => {
      if (!settings) return;
      const updated: Settings = { ...settings, language: next };
      setSettings(updated);
      try {
        const saved = await api.saveSettings(updated);
        setSettings(saved);
      } catch (error) {
        pushLog("error", String(error));
      }
    },
    [pushLog, settings],
  );

  const saveSettings = useCallback(
    async (next: Settings) => {
      try {
        const saved = await api.saveSettings(next);
        setSettings(saved);
        showNotice("ok", t("settings.saved"));
      } catch (error) {
        showNotice("error", String(error));
      }
    },
    [showNotice, t],
  );

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void onUpdateProgress((payload) => {
      setUpdateProgress(payload);
      if (payload.phase === "error") {
        setUpdateBusy(false);
        setUpdateError(payload.message);
      }
    }).then((fn) => {
      unlisten = fn;
    });
    return () => unlisten?.();
  }, []);

  const checkUpdate = useCallback(async () => {
    setUpdateChecking(true);
    setUpdateError(null);
    try {
      setUpdate(await api.checkForUpdate());
    } catch (error) {
      setUpdateError(String(error));
    } finally {
      setUpdateChecking(false);
    }
  }, []);

  const installUpdate = useCallback(async () => {
    setUpdateBusy(true);
    setUpdateError(null);
    try {
      await api.installUpdate();
    } catch (error) {
      setUpdateBusy(false);
      setUpdateError(String(error));
    }
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void onGameState((payload) => {
      setGameRunning(payload.running);
      setGameStartedAt(payload.running ? payload.startedAt : null);
      if (!payload.running) {
        showNotice(
          payload.exitCode === 0 || payload.exitCode === null ? "ok" : "error",
          `Minecraft ${payload.versionId} · ${payload.exitCode ?? "?"}`,
        );
        // Playtime is recorded by the backend when the game exits; refresh the stats.
        void api.getPlaytime().then(setPlaytime).catch(() => undefined);
      }
    }).then((fn) => {
      unlisten = fn;
    });
    return () => unlisten?.();
  }, [showNotice]);

  const startGame = useCallback(async () => {
    if (!selectedVersion || gameRunning) return;
    try {
      await api.launchGame(selectedVersion);
      setGameRunning(true);
      setGameStartedAt(Math.floor(Date.now() / 1000));
      showNotice("ok", `${selectedVersion} · ${t("home.launching")}`);
    } catch (error) {
      pushLog("error", String(error));
      showNotice("error", String(error));
    }
  }, [selectedVersion, gameRunning, pushLog, showNotice, t]);

  const stopGame = useCallback(async () => {
    try {
      await api.stopGame();
    } catch (error) {
      pushLog("error", String(error));
      showNotice("error", String(error));
    }
  }, [pushLog, showNotice]);

  const addAccount = useCallback(
    async (name: string) => {
      setAccountBusy(true);
      try {
        setAccounts(await api.addAccount(name));
        showNotice("ok", t("accounts.added", { name: name.trim() }));
        return true;
      } catch (error) {
        showNotice("error", String(error));
        return false;
      } finally {
        setAccountBusy(false);
      }
    },
    [showNotice, t],
  );

  const createProfile = useCallback(
    async (name: string, build: ExclusiveVersion) => {
      setProfileBusy(true);
      try {
        await api.createProfile(name.trim(), build.baseVersion, build.loader as ProfileLoader, build.id);
        setProfiles(await api.listProfiles());
        showNotice("ok", t("profiles.created", { name: name.trim() }));
        return true;
      } catch (error) {
        showNotice("error", String(error));
        return false;
      } finally {
        setProfileBusy(false);
      }
    },
    [showNotice, t],
  );

  const deleteProfile = useCallback(
    async (profileId: string) => {
      try {
        setProfiles(await api.deleteProfile(profileId));
        showNotice("ok", t("profiles.deleted"));
      } catch (error) {
        showNotice("error", String(error));
      }
    },
    [showNotice, t],
  );

  const activateProfile = useCallback(
    async (profileId: string | null) => {
      try {
        setProfiles(await api.setActiveProfile(profileId));
        if (profileId) showNotice("ok", t("profiles.activated"));
      } catch (error) {
        showNotice("error", String(error));
      }
    },
    [showNotice, t],
  );

  const replaceProfile = useCallback((profile: Profile) => {
    setProfiles((current) =>
      current
        ? { ...current, profiles: current.profiles.map((item) => (item.id === profile.id ? profile : item)) }
        : current,
    );
  }, []);

  const activateAccount = useCallback(
    async (id: string) => {
      setAccountBusy(true);
      try {
        setAccounts(await api.setActiveAccount(id));
      } catch (error) {
        showNotice("error", String(error));
      } finally {
        setAccountBusy(false);
      }
    },
    [showNotice],
  );

  const removeAccount = useCallback(
    async (id: string) => {
      setAccountBusy(true);
      try {
        setAccounts(await api.removeAccount(id));
      } catch (error) {
        showNotice("error", String(error));
      } finally {
        setAccountBusy(false);
      }
    },
    [showNotice],
  );

  const openReleasePage = useCallback(async () => {
    try {
      await api.openReleasePage();
    } catch (error) {
      pushLog("error", String(error));
    }
  }, [pushLog]);

  const refreshVersions = useCallback(async () => {
    setLoadingVersions(true);
    try {
      const list = await api.listVersions(true);
      setVersions(list);
      setVersionsError(null);
      pushLog("info", `Version manifest refreshed (${list.versions.length} versions, source: ${list.source})`);
    } catch (error) {
      setVersionsError(String(error));
      pushLog("error", String(error));
    } finally {
      setLoadingVersions(false);
    }
  }, [pushLog]);

  const openGameDir = useCallback(async () => {
    try {
      const path = await api.openGameDir();
      pushLog("info", `Opened ${path}`);
    } catch (error) {
      pushLog("error", String(error));
    }
  }, [pushLog]);

  const openConfigDir = useCallback(async () => {
    try {
      await api.openConfigDir();
    } catch (error) {
      pushLog("error", String(error));
    }
  }, [pushLog]);

  // --------------------------------------------------------------------- views
  if (fatal) {
    return (
      <div className="shell" style={{ gridTemplateColumns: "1fr", placeItems: "center" }}>
        <div className="card" style={{ maxWidth: 460, textAlign: "center" }}>
          <Logo size={64} id="fatal" />
          <h2 style={{ marginTop: 14 }}>{t("common.error")}</h2>
          <p className="card__hint" style={{ marginTop: 8 }}>
            {fatal}
          </p>
          <button
            type="button"
            className="button button--primary"
            style={{ marginTop: 18 }}
            onClick={() => window.location.reload()}
          >
            {t("common.retry")}
          </button>
        </div>
      </div>
    );
  }

  if (!settings || !system) {
    return (
      <SplashScreen label={t("common.loading")} />
    );
  }

  const titles: Record<Route, { title: string; subtitle: string }> = {
    home: { title: t("nav.home"), subtitle: t("app.tagline") },
    versions: { title: t("versions.title"), subtitle: t("versions.subtitle") },
    profiles: { title: t("profiles.title"), subtitle: t("profiles.subtitle") },
    accounts: { title: t("accounts.title"), subtitle: t("accounts.subtitle") },
    settings: { title: t("settings.title"), subtitle: t("settings.subtitle") },
    about: { title: t("about.title"), subtitle: t("about.subtitle") },
  };

  return (
    <LanguageProvider language={language}>
      <div className="shell">
        <Sidebar
          route={route}
          onNavigate={setRoute}
          language={language}
          onChangeLanguage={changeLanguage}
          appVersion={appInfo?.version ?? system.appVersion}
          installedCount={installed.filter((entry) => entry.hasClient).length}
        />

        <div className="main">
          <TopBar
            title={titles[route].title}
            subtitle={titles[route].subtitle}
            actions={
              <>
                <button
                  type="button"
                  className="icon-button"
                  title={t("versions.refresh")}
                  onClick={refreshVersions}
                  disabled={loadingVersions}
                >
                  {loadingVersions ? <span className="spinner" /> : <IconRefresh size={17} />}
                </button>
                <button
                  type="button"
                  className="icon-button"
                  title={t("home.openFolder")}
                  onClick={openGameDir}
                >
                  <IconFolder size={17} />
                </button>
              </>
            }
          />

          {isBrowserPreview() ? (
            <div className="preview-note">
              <IconAlert size={16} />
              <span>{t("common.preview")}</span>
            </div>
          ) : null}

          <div className="content">
            {route === "home" ? (
              <>
                <HomeView
                  settings={settings}
                  system={system}
                  versions={versions}
                  installed={installed}
                  selectedVersion={selectedVersion}
                  onSelectVersion={setSelectedVersion}
                  detail={detail}
                  javaList={javaList}
                  installing={installing}
                  cancelling={cancelling}
                  progress={progress}
                  onInstall={() => void startInstall()}
                  onPlay={() => void startGame()}
                  gameRunning={gameRunning}
                  onCancel={() => void cancelInstall()}
                  onOpenFolder={() => void openGameDir()}
                  onStop={() => void stopGame()}
                  gameStartedAt={gameStartedAt}
                  playtime={playtime[selectedVersion]}
                  accounts={accounts}
                  onActivateAccount={(id) => void activateAccount(id)}
                  onOpenAccounts={() => setRoute("accounts")}
                />
                <LogConsole entries={logs} onClear={() => setLogs([])} />
              </>
            ) : null}

            {route === "versions" ? (
              <VersionsView
                versions={versions}
                error={versionsError}
                installed={installed}
                selectedVersion={selectedVersion}
                onSelectVersion={setSelectedVersion}
                onInstall={(version) => void startInstall(version)}
                onRefresh={() => void refreshVersions()}
                installing={installing}
                loading={loadingVersions}
                exclusive={exclusive}
              />
            ) : null}

            {route === "profiles" ? (
              <ProfilesView
                store={profiles}
                builds={exclusive.filter((build) => build.status === "ready")}
                curseforgeReady={Boolean(settings?.curseforgeApiKey?.trim())}
                busy={profileBusy}
                onCreate={createProfile}
                onDelete={(id) => void deleteProfile(id)}
                onActivate={(id) => void activateProfile(id)}
                onInstalled={(profile, name, dependencies) => {
                  replaceProfile(profile);
                  showNotice(
                    "ok",
                    dependencies > 0
                      ? t("mods.addedWithDeps", { name, count: dependencies })
                      : t("mods.added", { name }),
                  );
                }}
                onRemoved={(profile, name) => {
                  replaceProfile(profile);
                  showNotice("ok", t("mods.removed", { name }));
                }}
                onError={(message) => showNotice("error", message)}
              />
            ) : null}

            {route === "accounts" ? (
              <AccountsView
                store={accounts}
                busy={accountBusy}
                onAdd={addAccount}
                onActivate={(id) => void activateAccount(id)}
                onRemove={(id) => void removeAccount(id)}
              />
            ) : null}

            {route === "settings" ? (
              <SettingsView
                settings={settings}
                system={system}
                javaList={javaList}
                javaScanning={javaScanning}
                javaRequired={javaRequired}
                onSave={saveSettings}
                onScanJava={() => void scanJava(javaRequired)}
                onOpenGameDir={() => void openGameDir()}
                onOpenConfigDir={() => void openConfigDir()}
              />
            ) : null}

            {route === "about" ? (
              <AboutView
                appInfo={appInfo}
                system={system}
                update={update}
                updateChecking={updateChecking}
                updateBusy={updateBusy}
                updateProgress={updateProgress}
                updateError={updateError}
                onCheckUpdate={() => void checkUpdate()}
                onInstallUpdate={() => void installUpdate()}
                onOpenRelease={() => void openReleasePage()}
              />
            ) : null}
          </div>
        </div>

        {notice ? (
          <div className={`notice${notice.tone === "error" ? " notice--error" : ""}`}>
            {notice.tone === "error" ? <IconAlert size={16} /> : <Logo size={16} id="notice" />}
            <span>{notice.text}</span>
            <button type="button" className="icon-button" onClick={() => setNotice(null)}>
              <IconClose size={14} />
            </button>
          </div>
        ) : null}
      </div>
    </LanguageProvider>
  );
}
