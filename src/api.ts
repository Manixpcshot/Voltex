/**
 * Typed bridge between the React UI and the Rust core.
 *
 * Every value shown in the interface comes from one of these calls or from a
 * Tauri event — the UI never computes Minecraft data itself.
 */
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import * as demo from "./demo";

export type VersionKind = "release" | "snapshot" | "old_beta" | "old_alpha" | (string & {});

export interface VersionSummary {
  id: string;
  kind: VersionKind;
  url: string;
  time: string;
  releaseTime: string;
  sha1?: string | null;
  complianceLevel?: number | null;
}

export interface VersionsResponse {
  latestRelease: string;
  latestSnapshot: string;
  versions: VersionSummary[];
  /** Where the list came from: the official host, a mirror, or the offline cache. */
  source: "official" | "mirror" | "cache";
  /** Unix seconds when the manifest was downloaded (or cached). */
  fetchedAt: number;
  notice: string | null;
}

export interface UpdateInfo {
  currentVersion: string;
  latestVersion: string;
  available: boolean;
  releaseUrl: string;
  notes: string | null;
  canSelfInstall: boolean;
  installerSize: number;
}

export interface UpdateProgress {
  /** `downloading`, `installing` or `error`. */
  phase: string;
  percent: number;
  message: string;
}

export const UPDATE_EVENT = "voltex://update";

export interface VersionDetail {
  id: string;
  kind: string;
  releaseTime: string;
  javaMajor: number;
  javaComponent: string;
  mainClass: string;
  assetIndexId: string;
  libraryCount: number;
  clientSha1: string;
  clientSize: number;
  assetCount: number;
  assetSize: number;
}

export interface Settings {
  language: "en" | "fa";
  ramMinMb: number;
  ramMaxMb: number;
  javaPath: string | null;
  gameDir: string;
  downloadConcurrency: number;
  jvmArgs: string;
  lastVersion: string | null;
  showSnapshots: boolean;
  closeLauncherOnStart: boolean;
  playerName: string;
  /** What the launcher does when the game starts. */
  onPlay: "minimize" | "close" | "stay";
  theme: ThemeId;
  /** Your own CurseForge API key. Stored only in launcher settings. */
  curseforgeApiKey: string;
  /** `lite` turns off glass, shadows and animations for weaker GPUs. */
  uiPerformance: "full" | "lite";
  /** Eased scrolling for long pages. */
  smoothScroll: boolean;
}

/** "voltex" is the Voltex HUD, downloaded straight from its GitHub release. */
export type ModProvider = "modrinth" | "curseforge" | "voltex";

export interface ModHit {
  provider: ModProvider;
  projectId: string;
  title: string;
  description: string;
  iconUrl: string | null;
  downloads: number;
}

export interface InstalledMod {
  provider: ModProvider;
  projectId: string;
  title: string;
  versionName: string;
  fileName: string;
  /** True when pulled in automatically as a required dependency. */
  dependency: boolean;
}

export type ProfileLoader = "fabric" | "forge" | "vanilla";

export interface Profile {
  id: string;
  name: string;
  gameVersion: string;
  loader: ProfileLoader;
  /** Launcher version this profile runs, e.g. voltex-fabric-1.21.4. */
  versionId: string;
  mods: InstalledMod[];
  createdAt: number;
}

export interface ProfileStore {
  profiles: Profile[];
  activeId: string | null;
}

export const THEME_IDS = ["violet", "light", "amber", "pink", "emerald", "ocean"] as const;
export type ThemeId = (typeof THEME_IDS)[number];

export interface Account {
  id: string;
  name: string;
  uuid: string;
  createdAt: number;
}

export interface AccountStore {
  accounts: Account[];
  activeId: string | null;
}

export interface GameState {
  running: boolean;
  exitCode: number | null;
  versionId: string;
  /** Unix seconds when the running session started. */
  startedAt: number | null;
}

export interface VersionPlaytime {
  totalSeconds: number;
  sessions: number;
  lastPlayed: number;
}

/** A curated build: vanilla base + Fabric + Voltex mod. */
export interface ExclusiveVersion {
  id: string;
  baseVersion: string;
  loader: string;
  loaderLabel: string;
  mods: string[];
  status: string;
}

export type PlaytimeMap = Record<string, VersionPlaytime>;

export const GAME_EVENT = "voltex://game";

export interface SystemInfo {
  totalMemoryMb: number;
  availableMemoryMb: number;
  cpuCount: number;
  os: string;
  arch: string;
  appVersion: string;
  configDir: string;
  defaultGameDir: string;
}

export interface AppInfo {
  name: string;
  version: string;
  identifier: string;
  tauriVersion: string;
}

export interface JavaInstallation {
  path: string;
  version: string;
  major: number;
  vendor: string;
  architecture: string;
  is64Bit: boolean;
  source: string;
  meetsRequirement: boolean;
}

export interface InstalledVersion {
  id: string;
  path: string;
  hasClient: boolean;
  installedAt: number | null;
}

export interface InstallReport {
  versionId: string;
  gameDir: string;
  downloadedFiles: number;
  skippedFiles: number;
  bytesDownloaded: number;
  elapsedMs: number;
  javaMajor: number;
  assetCount: number;
}

export interface ProgressEvent {
  stage: string;
  stageIndex: number;
  stageTotal: number;
  label: string;
  done: number;
  total: number;
  bytesDone: number;
  overall: number;
  finished: boolean;
}

export interface LogEvent {
  level: "info" | "warn" | "error" | "success" | string;
  message: string;
}

export const PROGRESS_EVENT = "voltex://progress";
export const LOG_EVENT = "voltex://log";

/** True when the UI runs inside the Tauri web view (real backend available). */
export const isTauri = (): boolean =>
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

/** True when the app is served by `vite dev` in a browser (design preview). */
export const isBrowserPreview = (): boolean => !isTauri();

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri()) {
    return demo.call<T>(command, args);
  }
  return invoke<T>(command, args);
}

export const api = {
  getSettings: () => call<Settings>("get_settings"),
  saveSettings: (settings: Settings) => call<Settings>("save_settings", { settings }),
  getSystemInfo: () => call<SystemInfo>("get_system_info"),
  getAppInfo: () => call<AppInfo>("get_app_info"),
  listVersions: (forceRefresh = false) =>
    call<VersionsResponse>("list_versions", { forceRefresh }),
  getVersionDetail: (versionId: string) =>
    call<VersionDetail>("get_version_detail", { versionId }),
  getInstalledVersions: () => call<InstalledVersion[]>("get_installed_versions"),
  installVersion: (versionId: string) => call<InstallReport>("install_version", { versionId }),
  cancelInstall: () => call<boolean>("cancel_install"),
  detectJava: (requiredMajor: number) =>
    call<JavaInstallation[]>("detect_java", { requiredMajor }),
  getJavaRequirement: (versionId: string) =>
    call<number>("get_java_requirement", { versionId }),
  checkForUpdate: () => call<UpdateInfo>("check_for_update"),
  installUpdate: () => call<void>("install_update"),
  openReleasePage: () => call<void>("open_release_page"),
  launchGame: (versionId: string) => call<void>("launch_game", { versionId }),
  stopGame: () => call<void>("stop_game"),
  listExclusiveVersions: () => call<ExclusiveVersion[]>("list_exclusive_versions"),
  getPlaytime: () => call<PlaytimeMap>("get_playtime"),
  listAccounts: () => call<AccountStore>("list_accounts"),
  addAccount: (name: string) => call<AccountStore>("add_account", { name }),
  setActiveAccount: (id: string) => call<AccountStore>("set_active_account", { id }),
  removeAccount: (id: string) => call<AccountStore>("remove_account", { id }),
  listProfiles: () => call<ProfileStore>("list_profiles"),
  createProfile: (name: string, gameVersion: string, loader: ProfileLoader, versionId: string) =>
    call<Profile>("create_profile", { name, gameVersion, loader, versionId }),
  deleteProfile: (profileId: string) => call<ProfileStore>("delete_profile", { profileId }),
  setActiveProfile: (profileId: string | null) =>
    call<ProfileStore>("set_active_profile", { profileId }),
  searchMods: (provider: ModProvider, query: string, gameVersion: string, loader: ProfileLoader) =>
    call<ModHit[]>("search_mods", { provider, query, gameVersion, loader }),
  installMod: (profileId: string, provider: ModProvider, projectId: string) =>
    call<Profile>("install_mod", { profileId, provider, projectId }),
  installVoltexHud: (profileId: string) => call<Profile>("install_voltex_hud", { profileId }),
  voltexHudAvailable: (loader: string, gameVersion: string) =>
    call<boolean>("voltex_hud_available", { loader, gameVersion }),
  removeMod: (profileId: string, provider: ModProvider, projectId: string) =>
    call<Profile>("remove_mod", { profileId, provider, projectId }),
  openGameDir: () => call<string>("open_game_dir"),
  openConfigDir: () => call<string>("open_config_dir"),
};

export function onProgress(handler: (payload: ProgressEvent) => void): Promise<UnlistenFn> {
  if (!isTauri()) {
    return Promise.resolve(demo.onProgress(handler));
  }
  return listen<ProgressEvent>(PROGRESS_EVENT, (event) => handler(event.payload));
}

export function onUpdateProgress(handler: (payload: UpdateProgress) => void): Promise<UnlistenFn> {
  if (!isTauri()) {
    return Promise.resolve(() => undefined);
  }
  return listen<UpdateProgress>(UPDATE_EVENT, (event) => handler(event.payload));
}

export function onGameState(handler: (payload: GameState) => void): Promise<UnlistenFn> {
  if (!isTauri()) {
    return Promise.resolve(() => undefined);
  }
  return listen<GameState>(GAME_EVENT, (event) => handler(event.payload));
}

export function onLog(handler: (payload: LogEvent) => void): Promise<UnlistenFn> {
  if (!isTauri()) {
    return Promise.resolve(demo.onLog(handler));
  }
  return listen<LogEvent>(LOG_EVENT, (event) => handler(event.payload));
}
