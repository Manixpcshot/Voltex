import { useEffect, useMemo, useState, type FormEvent } from "react";

import {
  api,
  type ExclusiveVersion,
  type InstalledMod,
  type ModHit,
  type Profile,
  type ProfileStore,
} from "../api";
import { useI18n } from "../language";
import { IconAlert, IconCheck, IconDownload, IconPlus, IconSearch, IconTrash } from "./Icons";

interface ProfilesViewProps {
  store: ProfileStore | null;
  builds: ExclusiveVersion[];
  curseforgeReady: boolean;
  busy: boolean;
  onCreate: (name: string, build: ExclusiveVersion) => Promise<boolean>;
  onDelete: (profileId: string) => void;
  onActivate: (profileId: string | null) => void;
  onInstalled: (profile: Profile, name: string, dependencies: number) => void;
  onRemoved: (profile: Profile, name: string) => void;
  onError: (message: string) => void;
}

const PROVIDERS: Array<{ id: "modrinth" | "curseforge"; labelKey: "mods.modrinth" | "mods.curseforge" }> = [
  { id: "modrinth", labelKey: "mods.modrinth" },
  { id: "curseforge", labelKey: "mods.curseforge" },
];

type ModSection = "manage" | "download";
const SECTIONS: Array<{ id: ModSection; labelKey: "mods.sectionManage" | "mods.sectionDownload" }> = [
  { id: "manage", labelKey: "mods.sectionManage" },
  { id: "download", labelKey: "mods.sectionDownload" },
];

export function ProfilesView({
  store,
  builds,
  curseforgeReady,
  busy,
  onCreate,
  onDelete,
  onActivate,
  onInstalled,
  onRemoved,
  onError,
}: ProfilesViewProps) {
  const { t } = useI18n();
  const profiles = store?.profiles ?? [];
  const activeId = store?.activeId ?? null;
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const selected = profiles.find((profile) => profile.id === selectedId) ?? profiles[0] ?? null;

  const [name, setName] = useState("");
  const [buildId, setBuildId] = useState("");
  const build = builds.find((entry) => entry.id === buildId) ?? builds[0] ?? null;

  const [section, setSection] = useState<ModSection>("manage");
  const [provider, setProvider] = useState<"modrinth" | "curseforge">("modrinth");
  // null while the check runs; false when this profile's loader and version have no Voltex HUD build.
  const [voltexSupported, setVoltexSupported] = useState<boolean | null>(null);
  const [voltexBusy, setVoltexBusy] = useState(false);
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<ModHit[] | null>(null);
  const [searching, setSearching] = useState(false);
  const [installingKey, setInstallingKey] = useState<string | null>(null);

  // Results belong to one profile and source; clear them when either changes.
  useEffect(() => {
    setResults(null);
    setQuery("");
  }, [selected?.id, provider]);

  // Ask the launcher whether this profile can take the Voltex HUD.
  useEffect(() => {
    setVoltexSupported(null);
    if (!selected) return;
    let cancelled = false;
    api
      .voltexHudAvailable(selected.loader, selected.gameVersion)
      .then((ok) => {
        if (!cancelled) setVoltexSupported(ok);
      })
      .catch(() => {
        if (!cancelled) setVoltexSupported(false);
      });
    return () => {
      cancelled = true;
    };
  }, [selected?.id, selected?.loader, selected?.gameVersion]);

  const voltexMod = selected?.mods.find((mod) => mod.provider === "voltex") ?? null;

  const installVoltex = async () => {
    if (!selected) return;
    setVoltexBusy(true);
    try {
      const profile = await api.installVoltexHud(selected.id);
      onInstalled(profile, t("mods.voltexTitle"), 0);
    } catch (error) {
      onError(String(error));
    } finally {
      setVoltexBusy(false);
    }
  };

  const installedKeys = useMemo(
    () => new Set((selected?.mods ?? []).map((mod) => `${mod.provider}:${mod.projectId}`)),
    [selected],
  );

  const submitCreate = async (event: FormEvent) => {
    event.preventDefault();
    if (busy || !build || name.trim().length === 0) return;
    const created = await onCreate(name, build);
    if (created) setName("");
  };

  const runSearch = async (event?: FormEvent) => {
    event?.preventDefault();
    if (!selected || query.trim().length === 0) return;
    if (selected.loader === "vanilla") {
      onError(t("mods.vanilla"));
      return;
    }
    if (provider === "curseforge" && !curseforgeReady) {
      onError(t("mods.keyNeeded"));
      return;
    }
    setSearching(true);
    try {
      setResults(await api.searchMods(provider, query, selected.gameVersion, selected.loader));
    } catch (error) {
      onError(String(error));
    } finally {
      setSearching(false);
    }
  };

  const install = async (hit: ModHit) => {
    if (!selected) return;
    const key = `${hit.provider}:${hit.projectId}`;
    setInstallingKey(key);
    try {
      const before = new Set(selected.mods.map((mod) => `${mod.provider}:${mod.projectId}`));
      const profile = await api.installMod(selected.id, hit.provider, hit.projectId);
      const added = profile.mods.filter((mod) => !before.has(`${mod.provider}:${mod.projectId}`));
      const dependencies = added.filter((mod) => mod.dependency).length;
      onInstalled(profile, hit.title, dependencies);
    } catch (error) {
      onError(String(error));
    } finally {
      setInstallingKey(null);
    }
  };

  const remove = async (mod: InstalledMod) => {
    if (!selected) return;
    try {
      const profile = await api.removeMod(selected.id, mod.provider, mod.projectId);
      onRemoved(profile, mod.title);
    } catch (error) {
      onError(String(error));
    }
  };

  return (
    <div className="profiles">
      <section className="card profiles__create-card">
        <div className="card__head">
          <span className="card__title">{t("profiles.create")}</span>
          <span className="card__hint">{t("profiles.subtitle")}</span>
        </div>
        {builds.length === 0 ? (
          <p className="card__hint">{t("profiles.noReadyBuilds")}</p>
        ) : (
          <form className="profiles__form" onSubmit={submitCreate}>
            <label className="field profiles__field">
              <span className="field__label">{t("profiles.name")}</span>
              <input
                className="input"
                type="text"
                maxLength={40}
                value={name}
                placeholder={t("profiles.namePlaceholder")}
                onChange={(event) => setName(event.target.value)}
              />
            </label>
            <label className="field profiles__field">
              <span className="field__label">{t("profiles.build")}</span>
              <select
                className="input"
                value={build?.id ?? ""}
                onChange={(event) => setBuildId(event.target.value)}
              >
                {builds.map((entry) => (
                  <option key={entry.id} value={entry.id}>
                    {`${entry.loaderLabel} · ${entry.baseVersion}`}
                  </option>
                ))}
              </select>
            </label>
            <button
              type="submit"
              className="button button--primary"
              disabled={busy || !build || name.trim().length === 0}
            >
              <IconPlus size={14} />
              {t("profiles.createButton")}
            </button>
          </form>
        )}
      </section>

      <div className="profiles__layout">
        <section className="card profiles__list">
          <div className="card__head">
            <span className="card__title">{t("profiles.list")}</span>
          </div>
          {profiles.length === 0 ? (
            <p className="card__hint">{t("profiles.empty")}</p>
          ) : (
            <ul className="profile-list">
              {profiles.map((profile) => {
                const isSelected = profile.id === selected?.id;
                const isActive = profile.id === activeId;
                return (
                  <li
                    key={profile.id}
                    className={`profile-row${isSelected ? " profile-row--selected" : ""}`}
                  >
                    <button
                      type="button"
                      className="profile-row__main"
                      onClick={() => setSelectedId(profile.id)}
                    >
                      <span className="profile-row__name">{profile.name}</span>
                      <span className="profile-row__sub">
                        {`${profile.loader} · ${profile.gameVersion} · ${t("profiles.modCount", { count: profile.mods.length })}`}
                      </span>
                    </button>
                    {isActive ? (
                      <span className="badge badge--success">
                        <IconCheck size={12} />
                        {t("profiles.active")}
                      </span>
                    ) : null}
                  </li>
                );
              })}
            </ul>
          )}
        </section>

        <section className="card profiles__detail">
          {selected ? (
            <>
              <div className="card__head">
                <span className="card__title">{selected.name}</span>
                <span className="card__hint">{selected.versionId}</span>
              </div>
              <div className="profiles__actions">
                {selected.id === activeId ? (
                  <button type="button" className="button button--ghost" onClick={() => onActivate(null)}>
                    {t("profiles.deactivate")}
                  </button>
                ) : (
                  <button
                    type="button"
                    className="button button--primary"
                    onClick={() => onActivate(selected.id)}
                  >
                    <IconCheck size={14} />
                    {t("profiles.activate")}
                  </button>
                )}
                <button
                  type="button"
                  className="button button--danger"
                  onClick={() => onDelete(selected.id)}
                >
                  <IconTrash size={14} />
                  {t("profiles.delete")}
                </button>
              </div>
              <p className="card__hint">{t("profiles.activeHint")}</p>

              <div className="mods">
                <div className="card__head">
                  <span className="card__title">{t("mods.title")}</span>
                  <span className="card__hint">{t("mods.targetHint")}</span>
                </div>

                <div className="mods__tabs" role="tablist">
                  {SECTIONS.map((entry) => (
                    <button
                      key={entry.id}
                      type="button"
                      role="tab"
                      aria-selected={section === entry.id}
                      className={`mods__tab${section === entry.id ? " mods__tab--active" : ""}`}
                      onClick={() => setSection(entry.id)}
                    >
                      {t(entry.labelKey)}
                    </button>
                  ))}
                </div>

                {section === "download" ? (
                  <>
                    <div className="voltex-card">
                      <div className="voltex-card__text">
                        <span className="mod-row__title">{t("mods.voltexTitle")}</span>
                        <span className="mod-row__desc">{t("mods.voltexHint")}</span>
                        <span className="mod-row__sub">{t("mods.voltexBuilds")}</span>
                        <span className="mod-row__sub">
                          {voltexMod
                            ? t("mods.voltexInstalled", { file: voltexMod.fileName })
                            : t("mods.voltexNotInstalled")}
                        </span>
                      </div>
                      {voltexSupported === false ? (
                        <p className="card__hint">{t("mods.voltexNoBuild")}</p>
                      ) : voltexSupported === true ? (
                        <button
                          type="button"
                          className="button button--primary"
                          disabled={voltexBusy || busy}
                          onClick={() => void installVoltex()}
                        >
                          <IconDownload size={14} />
                          {voltexBusy
                            ? t("mods.installing")
                            : voltexMod
                              ? t("mods.voltexUpdate")
                              : t("mods.voltexDownload")}
                        </button>
                      ) : null}
                    </div>

                    <div className="mods__tabs" role="tablist">
                      {PROVIDERS.map((entry) => (
                        <button
                          key={entry.id}
                          type="button"
                          role="tab"
                          aria-selected={provider === entry.id}
                          className={`mods__tab${provider === entry.id ? " mods__tab--active" : ""}`}
                          onClick={() => setProvider(entry.id)}
                        >
                          {t(entry.labelKey)}
                        </button>
                      ))}
                    </div>

                    {provider === "curseforge" && !curseforgeReady ? (
                      <p className="mods__warning">
                        <IconAlert size={14} />
                        {t("mods.keyNeeded")}
                      </p>
                    ) : null}

                    <form className="mods__search" onSubmit={runSearch}>
                      <label className="search" style={{ flex: 1 }}>
                        <IconSearch size={15} />
                        <input
                          type="text"
                          value={query}
                          placeholder={t("mods.searchPlaceholder")}
                          onChange={(event) => setQuery(event.target.value)}
                        />
                      </label>
                      <button type="submit" className="button button--primary" disabled={searching}>
                        {searching ? t("mods.searching") : t("mods.searchButton")}
                      </button>
                    </form>

                    {results ? (
                      results.length === 0 ? (
                        <p className="card__hint">
                          {t("mods.noResults", { version: selected.gameVersion, loader: selected.loader })}
                        </p>
                      ) : (
                        <ul className="mod-results">
                          {results.map((hit) => {
                            const key = `${hit.provider}:${hit.projectId}`;
                            const installed = installedKeys.has(key);
                            return (
                              <li key={key} className="mod-row">
                                {hit.iconUrl ? (
                                  <img className="mod-row__icon" src={hit.iconUrl} alt="" />
                                ) : (
                                  <span className="mod-row__icon mod-row__icon--empty" />
                                )}
                                <div className="mod-row__text">
                                  <span className="mod-row__title">{hit.title}</span>
                                  <span className="mod-row__desc">{hit.description}</span>
                                  <span className="mod-row__sub">
                                    {t("mods.downloads", { count: hit.downloads.toLocaleString() })}
                                  </span>
                                </div>
                                {installed ? (
                                  <span className="badge badge--muted">
                                    <IconCheck size={12} />
                                    {t("mods.installed")}
                                  </span>
                                ) : (
                                  <button
                                    type="button"
                                    className="button button--sm button--primary"
                                    disabled={installingKey !== null}
                                    onClick={() => void install(hit)}
                                  >
                                    <IconDownload size={14} />
                                    {installingKey === key ? t("mods.installing") : t("mods.install")}
                                  </button>
                                )}
                              </li>
                            );
                          })}
                        </ul>
                      )
                    ) : null}
                  </>
                ) : (
                  <>
                    <div className="card__head mods__installed-head">
                      <span className="card__title">{t("mods.installedList")}</span>
                    </div>
                    {selected.mods.length === 0 ? (
                      <p className="card__hint">{t("mods.noInstalled")}</p>
                    ) : (
                      <ul className="mod-installed">
                        {selected.mods.map((mod) => (
                          <li key={`${mod.provider}:${mod.projectId}`} className="mod-installed__row">
                            <div className="mod-row__text">
                              <span className="mod-row__title">
                                {mod.title}
                                {mod.dependency ? (
                                  <span className="badge badge--accent">{t("mods.dependency")}</span>
                                ) : null}
                              </span>
                              <span className="mod-row__sub">
                                {`${mod.provider === "voltex" ? "GitHub" : mod.provider} · ${
                                  mod.versionName || mod.fileName
                                }`}
                              </span>
                            </div>
                            <button
                              type="button"
                              className="button button--sm button--ghost"
                              onClick={() => void remove(mod)}
                            >
                              <IconTrash size={14} />
                              {t("mods.remove")}
                            </button>
                          </li>
                        ))}
                      </ul>
                    )}
                  </>
                )}
              </div>
            </>
          ) : (
            <p className="card__hint">{t("profiles.none")}</p>
          )}
        </section>
      </div>
    </div>
  );
}
