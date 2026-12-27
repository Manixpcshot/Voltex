/**
 * Design-preview backend.
 *
 * When the interface is opened in a normal browser (`npm run dev` without Tauri)
 * there is no Rust core behind it. This module answers the same commands with
 * clearly fake data so the layout and the progress UI can be reviewed. It is
 * never used inside the packaged desktop app.
 */
import type {
  AccountStore,
  Profile,
  AppInfo,
  UpdateInfo,
  InstallReport,
  InstalledVersion,
  JavaInstallation,
  LogEvent,
  ProgressEvent,
  Settings,
  SystemInfo,
  VersionDetail,
  VersionsResponse,
} from "./api";

const SETTINGS_KEY = "voltex.demo.settings";

const RELEASES: Array<[string, string]> = [
  ["1.21.4", "2024-12-03"],
  ["1.21.3", "2024-10-23"],
  ["1.21.1", "2024-08-08"],
  ["1.21", "2024-06-13"],
  ["1.20.6", "2024-04-29"],
  ["1.20.4", "2023-12-07"],
  ["1.20.1", "2023-06-12"],
  ["1.19.4", "2023-03-14"],
  ["1.18.2", "2022-02-28"],
  ["1.17.1", "2021-07-06"],
  ["1.16.5", "2021-01-14"],
  ["1.12.2", "2017-09-18"],
  ["1.8.9", "2015-12-09"],
  ["1.12", "2017-06-07"],
  ["1.7.10", "2014-06-26"],
  ["1.8", "2014-09-02"],
];

const OLD_VERSIONS: Array<[string, string, "old_beta" | "old_alpha"]> = [
  ["b1.7.3", "2011-07-08", "old_beta"],
  ["a1.2.6", "2010-12-08", "old_alpha"],
];

const SNAPSHOTS: Array<[string, string]> = [
  ["24w45a", "2024-11-06"],
  ["24w33a", "2024-08-15"],
  ["1.21.2-pre1", "2024-10-15"],
  ["23w45a", "2023-11-08"],
  ["22w13a", "2022-03-31"],
];

const demoAccounts: AccountStore = {
  accounts: [{ id: "demo-Player", name: "Player", uuid: "00000000-0000-3000-8000-000000000000", createdAt: 0 }],
  activeId: "demo-Player",
};

function fakeVersions(): VersionsResponse {
  const versions = [
    ...SNAPSHOTS.map(([id, time]) => ({
      id,
      kind: "snapshot" as const,
      url: "",
      time: `${time}T12:00:00+00:00`,
      releaseTime: `${time}T12:00:00+00:00`,
      sha1: null,
      complianceLevel: 1,
    })),
    ...RELEASES.map(([id, time]) => ({
      id,
      kind: "release" as const,
      url: "",
      time: `${time}T12:00:00+00:00`,
      releaseTime: `${time}T12:00:00+00:00`,
      sha1: null,
      complianceLevel: 1,
    })),
  ].sort((a, b) => (a.releaseTime < b.releaseTime ? 1 : -1));
  const old = OLD_VERSIONS.map(([id, time, kind]) => ({
    id,
    kind,
    url: "",
    time: `${time}T12:00:00+00:00`,
    releaseTime: `${time}T12:00:00+00:00`,
    sha1: null,
    complianceLevel: 0,
  }));
  return {
    latestRelease: "1.21.4",
    latestSnapshot: "24w45a",
    versions: [...versions, ...old],
    source: "official",
    fetchedAt: Math.floor(Date.now() / 1000),
    notice: null,
  };
}

function versionDetail(id: string): VersionDetail {
  const modern = id.startsWith("1.2") || id.startsWith("1.19") || id.startsWith("1.18");
  const javaMajor = id.startsWith("1.21") || id.startsWith("1.20") ? 21 : modern ? 17 : 8;
  return {
    id,
    kind: id.includes("w") || id.includes("pre") ? "snapshot" : "release",
    releaseTime: "2024-12-03T10:12:57+00:00",
    javaMajor,
    javaComponent: `java-runtime-delta`,
    mainClass: "net.minecraft.client.main.Main",
    assetIndexId: id,
    libraryCount: 62,
    clientSha1: "f1d6b2de1b9d1c8a5f3e3c1d0a4f1b2c3d4e5f60",
    clientSize: 27_610_544,
    assetCount: 3412,
    assetSize: 612_884_122,
  };
}

const DEMO_JAVA: JavaInstallation[] = [
  {
    path: "C:\\Program Files\\Eclipse Adoptium\\jdk-21.0.5.11-hotspot\\bin\\java.exe",
    version: "21.0.5",
    major: 21,
    vendor: "Eclipse Temurin",
    architecture: "x86_64",
    is64Bit: true,
    source: "vendor",
    meetsRequirement: true,
  },
  {
    path: "C:\\Program Files\\Java\\jdk-17\\bin\\java.exe",
    version: "17.0.12",
    major: 17,
    vendor: "Oracle JDK",
    architecture: "x86_64",
    is64Bit: true,
    source: "vendor",
    meetsRequirement: true,
  },
  {
    path: "C:\\Program Files (x86)\\Java\\jre1.8.0_401\\bin\\java.exe",
    version: "1.8.0_401",
    major: 8,
    vendor: "Oracle JDK",
    architecture: "x86",
    is64Bit: false,
    source: "vendor",
    meetsRequirement: false,
  },
];

function defaultSettings(): Settings {
  return {
    language: "en",
    ramMinMb: 512,
    ramMaxMb: 4096,
    javaPath: null,
    gameDir: "C:\\Users\\Player\\AppData\\Roaming\\Voltex\\minecraft",
    downloadConcurrency: 12,
    jvmArgs: "",
    playerName: "Player",
    onPlay: "minimize",
    theme: "violet",
    curseforgeApiKey: "",
    uiPerformance: "full",
    smoothScroll: true,
    lastVersion: "1.21.4",
    showSnapshots: false,
    closeLauncherOnStart: false,
  };
}

function loadSettings(): Settings {
  try {
    const raw = window.localStorage.getItem(SETTINGS_KEY);
    if (raw) {
      return { ...defaultSettings(), ...(JSON.parse(raw) as Partial<Settings>) };
    }
  } catch {
    /* ignore corrupted demo settings */
  }
  return defaultSettings();
}

function storeSettings(settings: Settings) {
  try {
    window.localStorage.setItem(SETTINGS_KEY, JSON.stringify(settings));
  } catch {
    /* ignore quota errors */
  }
}

// --- fake event bus --------------------------------------------------------
type ProgressHandler = (payload: ProgressEvent) => void;
type LogHandler = (payload: LogEvent) => void;

const progressHandlers = new Set<ProgressHandler>();
const logHandlers = new Set<LogHandler>();

const emitProgress = (payload: ProgressEvent) => progressHandlers.forEach((fn) => fn(payload));
const emitLog = (payload: LogEvent) => logHandlers.forEach((fn) => fn(payload));

export function onProgress(handler: ProgressHandler): () => void {
  progressHandlers.add(handler);
  return () => progressHandlers.delete(handler);
}

export function onLog(handler: LogHandler): () => void {
  logHandlers.add(handler);
  return () => logHandlers.delete(handler);
}

const STAGES = ["manifest", "version", "client", "libraries", "asset_index", "assets"];

async function simulateInstall(versionId: string): Promise<InstallReport> {
  const started = Date.now();
  emitLog({ level: "info", message: `[preview] Installing Minecraft ${versionId}` });

  for (let index = 0; index < STAGES.length; index += 1) {
    const stage = STAGES[index];
    const total = stage === "assets" ? 3412 : stage === "libraries" ? 62 : 1;
    emitProgress({
      stage,
      stageIndex: index,
      stageTotal: STAGES.length,
      label: stage,
      done: 0,
      total,
      bytesDone: 0,
      overall: (index / STAGES.length) * 100,
      finished: false,
    });
    const steps = 18;
    for (let step = 1; step <= steps; step += 1) {
      await new Promise((resolve) => window.setTimeout(resolve, 45));
      emitProgress({
        stage,
        stageIndex: index,
        stageTotal: STAGES.length,
        label: `${stage}/${Math.ceil((total * step) / steps)}`,
        done: Math.ceil((total * step) / steps),
        total,
        bytesDone: step * 180_000,
        overall: ((index + step / steps) / STAGES.length) * 100,
        finished: false,
      });
    }
    emitLog({ level: "info", message: `[preview] stage ${stage} finished` });
  }

  emitProgress({
    stage: "done",
    stageIndex: STAGES.length,
    stageTotal: STAGES.length,
    label: "",
    done: 1,
    total: 1,
    bytesDone: 0,
    overall: 100,
    finished: true,
  });
  emitLog({ level: "success", message: `[preview] ${versionId} is ready` });

  return {
    versionId,
    gameDir: loadSettings().gameDir,
    downloadedFiles: 3475,
    skippedFiles: 0,
    bytesDownloaded: 640_494_666,
    elapsedMs: Date.now() - started,
    javaMajor: 21,
    assetCount: 3412,
  };
}

const demoProfiles: { profiles: Profile[]; activeId: string | null } = {
  profiles: [],
  activeId: null,
};

export async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  switch (command) {
    case "get_settings":
      return loadSettings() as unknown as T;
    case "save_settings": {
      const settings = (args?.settings ?? loadSettings()) as Settings;
      storeSettings(settings);
      return settings as unknown as T;
    }
    case "get_system_info":
      return {
        totalMemoryMb: 16384,
        availableMemoryMb: 9124,
        cpuCount: 8,
        os: "windows",
        arch: "x86_64",
        appVersion: "0.1.0",
        configDir: "C:\\Users\\Player\\AppData\\Roaming\\Voltex",
        defaultGameDir: "C:\\Users\\Player\\AppData\\Roaming\\Voltex\\minecraft",
      } satisfies SystemInfo as unknown as T;
    case "get_app_info":
      return {
        name: "Voltex Launcher",
        version: "0.2.0",
        identifier: "app.voltex.launcher",
        tauriVersion: "2",
      } satisfies AppInfo as unknown as T;
    case "check_for_update":
      return {
        currentVersion: "0.2.0",
        latestVersion: "0.2.0",
        available: false,
        releaseUrl: "https://github.com/Manixpcshot/Voltex/releases/latest",
        notes: null,
        canSelfInstall: false,
        installerSize: 0,
      } satisfies UpdateInfo as unknown as T;
    case "list_accounts":
      return demoAccounts as unknown as T;
    case "add_account": {
      const name = String(args?.name ?? "").trim();
      if (!/^[A-Za-z0-9_]{3,16}$/.test(name)) throw new Error("the name must be 3-16 letters, digits or _");
      if (demoAccounts.accounts.some((a) => a.name.toLowerCase() === name.toLowerCase()))
        throw new Error(`an account named ${name} already exists`);
      const account = { id: `demo-${name}`, name, uuid: `00000000-0000-3000-8000-${name.padEnd(12, "0").slice(0, 12)}`, createdAt: 0 };
      demoAccounts.accounts.push(account);
      demoAccounts.activeId ??= account.id;
      return demoAccounts as unknown as T;
    }
    case "set_active_account":
      demoAccounts.activeId = String(args?.id ?? "");
      return demoAccounts as unknown as T;
    case "remove_account": {
      const id = String(args?.id ?? "");
      demoAccounts.accounts = demoAccounts.accounts.filter((a) => a.id !== id);
      if (demoAccounts.activeId === id) demoAccounts.activeId = demoAccounts.accounts[0]?.id ?? null;
      return demoAccounts as unknown as T;
    }
    case "list_exclusive_versions":
      return [
        {
          id: "voltex-fabric-1.21.4",
          baseVersion: "1.21.4",
          loader: "fabric",
          loaderLabel: "Fabric",
          mods: ["Fabric API", "Voltex HUD (FPS · CPS · WASD · Right Shift)"],
          status: "ready",
        },
        {
          id: "voltex-fabric-1.20.1",
          baseVersion: "1.20.1",
          loader: "fabric",
          loaderLabel: "Fabric",
          mods: ["Fabric API", "Voltex HUD (FPS · CPS · WASD · Right Shift)"],
          status: "ready",
        },
        {
          id: "voltex-forge-1.8.9",
          baseVersion: "1.8.9",
          loader: "forge",
          loaderLabel: "Forge",
          mods: ["Forge", "Voltex HUD (FPS · CPS · WASD · Right Shift)"],
          status: "ready",
        },
      ] as unknown as T;
    case "stop_game":
      return undefined as unknown as T;
    case "get_playtime":
      return { "1.21.4": { totalSeconds: 12180, sessions: 9, lastPlayed: 1766500000 } } as unknown as T;
    case "launch_game":
      return undefined as unknown as T;
    case "install_update":
    case "open_release_page":
      return undefined as unknown as T;
    case "list_versions":
      return fakeVersions() as unknown as T;
    case "get_version_detail":
      return versionDetail(String(args?.versionId ?? "1.21.4")) as unknown as T;
    case "get_installed_versions": {
      const settings = loadSettings();
      const installed: InstalledVersion[] = settings.lastVersion
        ? [
            {
              id: settings.lastVersion,
              path: `${settings.gameDir}\\versions\\${settings.lastVersion}`,
              hasClient: true,
              installedAt: Math.floor(Date.now() / 1000),
            },
          ]
        : [];
      return installed as unknown as T;
    }
    case "install_version":
      return (await simulateInstall(String(args?.versionId ?? "1.21.4"))) as unknown as T;
    case "cancel_install":
      return true as unknown as T;
    case "detect_java":
      return DEMO_JAVA as unknown as T;
    case "get_java_requirement":
      return versionDetail(String(args?.versionId ?? "1.21.4")).javaMajor as unknown as T;
    case "open_game_dir":
      return loadSettings().gameDir as unknown as T;
    case "open_config_dir":
      return "C:\\Users\\Player\\AppData\\Roaming\\Voltex" as unknown as T;
    case "list_profiles":
      return demoProfiles as unknown as T;
    case "create_profile": {
      const profile: Profile = {
        id: `demo-${demoProfiles.profiles.length + 1}`,
        name: String(args?.name ?? "Profile"),
        gameVersion: String(args?.gameVersion ?? "1.21.4"),
        loader: (args?.loader as Profile["loader"]) ?? "fabric",
        versionId: String(args?.versionId ?? "voltex-fabric-1.21.4"),
        mods: [],
        createdAt: Date.now(),
      };
      demoProfiles.profiles.push(profile);
      return profile as unknown as T;
    }
    case "delete_profile":
      demoProfiles.profiles = demoProfiles.profiles.filter((p) => p.id !== args?.profileId);
      if (demoProfiles.activeId === args?.profileId) demoProfiles.activeId = null;
      return demoProfiles as unknown as T;
    case "set_active_profile":
      demoProfiles.activeId = (args?.profileId as string | null) ?? null;
      return demoProfiles as unknown as T;
    case "search_mods":
      return [
        {
          provider: args?.provider ?? "modrinth",
          projectId: "demo-mod",
          title: `Demo mod for ${String(args?.query ?? "")}`,
          description: "Preview only. Real search runs in the desktop launcher.",
          iconUrl: null,
          downloads: 12345,
        },
      ] as unknown as T;
    case "install_mod":
    case "remove_mod": {
      const profile = demoProfiles.profiles.find((p) => p.id === args?.profileId);
      if (!profile) throw new Error("profile does not exist");
      if (command === "install_mod") {
        profile.mods.push({
          provider: args?.provider as Profile["mods"][number]["provider"],
          projectId: String(args?.projectId),
          title: `Demo mod ${String(args?.projectId)}`,
          versionName: "1.0.0",
          fileName: `demo-${String(args?.projectId)}.jar`,
          dependency: false,
        });
      } else {
        profile.mods = profile.mods.filter(
          (m) => !(m.provider === args?.provider && m.projectId === args?.projectId),
        );
      }
      return profile as unknown as T;
    }
    case "install_voltex_hud": {
      const profile = demoProfiles.profiles.find((p) => p.id === args?.profileId);
      if (!profile) throw new Error("profile does not exist");
      profile.mods = profile.mods.filter((m) => m.provider !== "voltex");
      profile.mods.push({
        provider: "voltex",
        projectId: "voltex-hud",
        title: "Voltex HUD",
        versionName: "latest",
        fileName: `voltex-hud-${profile.loader}-${profile.gameVersion}.jar`,
        dependency: false,
      });
      return profile as unknown as T;
    }
    case "voltex_hud_available":
      return (["forge:1.8.9", "fabric:1.21.4", "fabric:1.20.1"].includes(
        `${String(args?.loader)}:${String(args?.gameVersion)}`,
      )) as unknown as T;
    default:
      throw new Error(`[preview] command "${command}" is not available in the browser preview`);
  }
}
