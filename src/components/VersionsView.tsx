import { useMemo, useState } from "react";

import type { InstalledVersion, VersionSummary, VersionsResponse } from "../api";
import { formatDate } from "../format";
import { useI18n } from "../language";
import type { TranslationKey } from "../i18n";
import type { ExclusiveVersion } from "../api";
import { IconDownload, IconRefresh, IconSearch } from "./Icons";

type Filter = "release" | "snapshot" | "beta" | "alpha" | "exclusive";

/** How many rows are rendered at once; the rest is revealed by "Show more". */
const PAGE_SIZE = 60;

interface VersionsViewProps {
  versions: VersionsResponse | null;
  error: string | null;
  installed: InstalledVersion[];
  selectedVersion: string;
  onSelectVersion: (version: string) => void;
  onInstall: (version: string) => void;
  onRefresh: () => void;
  installing: boolean;
  loading: boolean;
  exclusive: ExclusiveVersion[];
}

function matchesFilter(version: VersionSummary, filter: Filter): boolean {
  switch (filter) {
    case "release":
      return version.kind === "release";
    case "snapshot":
      return version.kind === "snapshot";
    case "beta":
      return version.kind === "old_beta";
    case "alpha":
      return version.kind === "old_alpha";
    case "exclusive":
      return false;
  }
}

const SOURCE_KEYS: Record<VersionsResponse["source"], TranslationKey> = {
  official: "versions.source.official",
  mirror: "versions.source.mirror",
  cache: "versions.source.cache",
};

const KIND_KEYS: Record<string, TranslationKey> = {
  release: "versions.kind.release",
  snapshot: "versions.kind.snapshot",
  old_beta: "versions.kind.old_beta",
  old_alpha: "versions.kind.old_alpha",
};

export function VersionsView({
  versions,
  error,
  installed,
  selectedVersion,
  onSelectVersion,
  onInstall,
  onRefresh,
  installing,
  loading,
  exclusive,
}: VersionsViewProps) {
  const { t, language } = useI18n();
  const [filter, setFilter] = useState<Filter>("release");
  const [query, setQuery] = useState("");
  const [limit, setLimit] = useState(PAGE_SIZE);

  const installedIds = useMemo(
    () => new Set(installed.filter((entry) => entry.hasClient).map((entry) => entry.id)),
    [installed],
  );

  const matching = useMemo(() => {
    const needle = query.trim().toLowerCase();
    return (versions?.versions ?? []).filter(
      (version) => matchesFilter(version, filter) && version.id.toLowerCase().includes(needle),
    );
  }, [versions, filter, query]);

  const rows = matching.slice(0, limit);

  const counts = useMemo(() => {
    const list = versions?.versions ?? [];
    return {
      release: list.filter((v) => matchesFilter(v, "release")).length,
      snapshot: list.filter((v) => matchesFilter(v, "snapshot")).length,
      beta: list.filter((v) => matchesFilter(v, "beta")).length,
      alpha: list.filter((v) => matchesFilter(v, "alpha")).length,
      exclusive: exclusive.length,
    };
  }, [versions, exclusive]);

  const filters: Array<{ key: Filter; label: string }> = [
    { key: "release", label: t("versions.filter.release") },
    { key: "snapshot", label: t("versions.filter.snapshot") },
    { key: "beta", label: t("versions.filter.beta") },
    { key: "alpha", label: t("versions.filter.alpha") },
    { key: "exclusive", label: t("versions.filter.exclusive") },
  ];

  const changeFilter = (next: Filter) => {
    setFilter(next);
    setLimit(PAGE_SIZE);
  };

  const sourceLabel = versions ? t(SOURCE_KEYS[versions.source]) : "";

  const latestTiles = versions
    ? [
        { kind: "release", id: versions.latestRelease },
        { kind: "snapshot", id: versions.latestSnapshot },
      ]
    : [];

  return (
    <div className="versions-page">
      {/* ----------------------------------------------------- header */}
      {versions ? (
        <section className="card versions-hero">
          <div className="versions-hero__tiles">
            {latestTiles.map((tile) => {
              const entry = versions.versions.find((v) => v.id === tile.id);
              const isSelected = selectedVersion === tile.id;
              const isInstalled = installedIds.has(tile.id);
              return (
                <div
                  key={tile.kind}
                  className={`version-tile${isSelected ? " version-tile--selected" : ""}`}
                >
                  <span className="version-tile__label">
                    {tile.kind === "release" ? t("versions.latestRelease") : t("versions.latestSnapshot")}
                  </span>
                  <span className="version-tile__id num">{tile.id || "—"}</span>
                  <span className="version-tile__meta">
                    {entry ? formatDate(entry.releaseTime, language) : ""}
                  </span>
                  <div className="version-tile__actions">
                    <button
                      type="button"
                      className="button button--sm"
                      onClick={() => onSelectVersion(tile.id)}
                      disabled={!tile.id}
                    >
                      {t("versions.select")}
                    </button>
                    <button
                      type="button"
                      className="button button--sm button--primary"
                      disabled={installing || !tile.id}
                      onClick={() => {
                        onSelectVersion(tile.id);
                        onInstall(tile.id);
                      }}
                    >
                      <IconDownload size={14} />
                      {isInstalled ? t("versions.reinstall") : t("versions.install")}
                    </button>
                  </div>
                </div>
              );
            })}
          </div>

          <div className="versions-hero__status">
            <span
              className={`badge ${versions.source === "official" ? "badge--success" : "badge--muted"}`}
            >
              {sourceLabel}
            </span>
            <span className="field__hint">
              {t("versions.updatedAt", {
                time: formatDate(new Date(versions.fetchedAt * 1000).toISOString(), language),
              })}
            </span>
          </div>

          {versions.notice ? <div className="disclaimer versions-hero__notice">{versions.notice}</div> : null}
        </section>
      ) : null}

      {/* ----------------------------------------------------- toolbar */}
      <section className="card">
        <div className="toolbar">
          <div className="segmented" role="group">
            {filters.map((entry) => (
              <button
                key={entry.key}
                type="button"
                aria-pressed={filter === entry.key}
                onClick={() => changeFilter(entry.key)}
              >
                {entry.label}
                <span className="segmented__count num">{counts[entry.key]}</span>
              </button>
            ))}
          </div>

          <label className="search">
            <IconSearch size={15} />
            <input
              type="search"
              value={query}
              placeholder={t("versions.search")}
              onChange={(event) => {
                setQuery(event.target.value);
                setLimit(PAGE_SIZE);
              }}
            />
          </label>

          <button
            type="button"
            className="button button--sm"
            style={{ marginInlineStart: "auto" }}
            onClick={onRefresh}
            disabled={loading}
          >
            {loading ? <span className="spinner" /> : <IconRefresh size={14} />}
            {t("versions.refresh")}
          </button>
        </div>
      </section>

      {/* ----------------------------------------------------- list */}
      <section className="card">
        {filter === "exclusive" ? (
          <div className="exclusive-grid">
            {exclusive.length === 0 ? <div className="empty">{t("versions.empty")}</div> : null}
            {exclusive.map((entry) => (
              <article key={entry.id} className="exclusive-card">
                <div className="exclusive-card__head">
                  <span className="badge badge--accent">{entry.loaderLabel}</span>
                  <span className="badge badge--muted num">
                    {t("exclusive.base", { version: entry.baseVersion })}
                  </span>
                </div>
                <h3 className="exclusive-card__title num">{entry.id}</h3>
                <span className="field__hint">{t("exclusive.hint")}</span>
                <ul className="exclusive-card__mods">
                  {entry.mods.map((mod) => (
                    <li key={mod}>{mod}</li>
                  ))}
                </ul>
                {entry.status === "ready" ? (
                  <button
                    type="button"
                    className="button button--sm button--primary"
                    onClick={() => onInstall(entry.id)}
                  >
                    {t("exclusive.install")}
                  </button>
                ) : (
                  <button type="button" className="button button--sm" disabled>
                    {t("exclusive.soon")}
                  </button>
                )}
              </article>
            ))}
          </div>
        ) : null}
        {filter !== "exclusive" && versions ? (
          <div className="versions-diag num">
            {t("versions.diag", {
              total: versions.versions.length,
              filtered: matching.length,
              shown: rows.length,
            })}
          </div>
        ) : null}
        {filter === "exclusive" ? null : !versions && error ? (
          <div className="empty versions-error">
            <strong>{t("versions.loadError")}</strong>
            <span className="versions-error__detail num">{error}</span>
            <span>{t("versions.loadErrorHint")}</span>
            <button type="button" className="button button--primary" onClick={onRefresh} disabled={loading}>
              {loading ? <span className="spinner" /> : <IconRefresh size={14} />}
              {t("common.retry")}
            </button>
          </div>
        ) : !versions ? (
          <div className="empty">{t("common.loading")}</div>
        ) : rows.length === 0 ? (
          <div className="empty">{t("versions.empty")}</div>
        ) : (
          <>
            <div className="list">
              {rows.map((version) => {
                const isInstalled = installedIds.has(version.id);
                const isSelected = selectedVersion === version.id;
                return (
                  <div
                    key={version.id}
                    className={`row${isSelected ? " row--selected" : ""}`}
                    onClick={() => onSelectVersion(version.id)}
                  >
                    <div className="row__main">
                      <span className="row__title num">{version.id}</span>
                      <span className="row__meta">
                        <span className={`badge badge--${version.kind === "release" ? "primary" : "muted"}`}>
                          {t(KIND_KEYS[version.kind] ?? "versions.kind.old_alpha")}
                        </span>
                        <span>
                          {t("versions.releaseDate")}: {formatDate(version.releaseTime, language)}
                        </span>
                        {isInstalled ? (
                          <span className="badge badge--success">{t("versions.installed")}</span>
                        ) : null}
                      </span>
                    </div>
                    <div className="row__actions">
                      <button
                        type="button"
                        className={`button button--sm${isSelected ? " button--primary" : ""}`}
                        disabled={installing}
                        onClick={(event) => {
                          event.stopPropagation();
                          onSelectVersion(version.id);
                          onInstall(version.id);
                        }}
                      >
                        <IconDownload size={14} />
                        {isInstalled ? t("versions.reinstall") : t("versions.install")}
                      </button>
                    </div>
                  </div>
                );
              })}
            </div>

            {matching.length > rows.length ? (
              <div className="versions-more">
                <button
                  type="button"
                  className="button button--sm"
                  onClick={() => setLimit((current) => current + PAGE_SIZE)}
                >
                  {t("versions.showMore", { count: matching.length - rows.length })}
                </button>
              </div>
            ) : null}
          </>
        )}
      </section>
    </div>
  );
}
