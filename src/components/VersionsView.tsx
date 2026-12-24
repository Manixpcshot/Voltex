import { useMemo, useState } from "react";

import type { InstalledVersion, VersionsResponse } from "../api";
import { formatDate } from "../format";
import { useI18n } from "../language";
import { IconDownload, IconRefresh, IconSearch } from "./Icons";

type Filter = "all" | "release" | "snapshot";

interface VersionsViewProps {
  versions: VersionsResponse | null;
  installed: InstalledVersion[];
  selectedVersion: string;
  onSelectVersion: (version: string) => void;
  onInstall: (version: string) => void;
  onRefresh: () => void;
  installing: boolean;
  loading: boolean;
}

export function VersionsView({
  versions,
  installed,
  selectedVersion,
  onSelectVersion,
  onInstall,
  onRefresh,
  installing,
  loading,
}: VersionsViewProps) {
  const { t, language } = useI18n();
  const [filter, setFilter] = useState<Filter>("release");
  const [query, setQuery] = useState("");

  const installedIds = useMemo(
    () => new Set(installed.filter((entry) => entry.hasClient).map((entry) => entry.id)),
    [installed],
  );

  const rows = useMemo(() => {
    const list = versions?.versions ?? [];
    return list
      .filter((version) => (filter === "all" ? true : version.kind === filter))
      .filter((version) => version.id.toLowerCase().includes(query.trim().toLowerCase()))
      .slice(0, 220);
  }, [versions, filter, query]);

  const filters: Array<{ key: Filter; label: string }> = [
    { key: "release", label: t("versions.filter.release") },
    { key: "snapshot", label: t("versions.filter.snapshot") },
    { key: "all", label: t("versions.filter.all") },
  ];

  return (
    <>
      <section className="card">
        <div className="toolbar">
          <div className="segmented" role="group">
            {filters.map((entry) => (
              <button
                key={entry.key}
                type="button"
                aria-pressed={filter === entry.key}
                onClick={() => setFilter(entry.key)}
              >
                {entry.label}
              </button>
            ))}
          </div>

          <label className="search">
            <IconSearch size={15} />
            <input
              type="search"
              value={query}
              placeholder={t("versions.search")}
              onChange={(event) => setQuery(event.target.value)}
            />
          </label>

          <span className="badge badge--muted">
            {t("versions.count", { count: rows.length })}
          </span>

          <button
            type="button"
            className="button button--sm"
            style={{ marginInlineStart: "auto" }}
            onClick={onRefresh}
            disabled={loading}
          >
            <IconRefresh size={14} />
            {t("versions.refresh")}
          </button>
        </div>
      </section>

      <section className="card">
        {rows.length === 0 ? (
          <div className="empty">{loading ? t("common.loading") : t("versions.empty")}</div>
        ) : (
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
                    <span className="row__title">{version.id}</span>
                    <span className="row__meta">
                      <span className={`badge badge--${version.kind === "release" ? "primary" : "muted"}`}>
                        {version.kind}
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
        )}
      </section>
    </>
  );
}
