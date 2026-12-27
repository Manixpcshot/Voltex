import { useEffect, useState } from "react";

import { THEME_IDS, type JavaInstallation, type Settings, type SystemInfo } from "../api";
import type { Language, TranslationKey } from "../i18n";
import { LANGUAGES } from "../i18n";
import { useI18n } from "../language";
import { IconCheck, IconFolder, IconRefresh } from "./Icons";

interface SettingsViewProps {
  settings: Settings;
  system: SystemInfo;
  javaList: JavaInstallation[];
  javaScanning: boolean;
  javaRequired: number;
  onSave: (settings: Settings) => Promise<void>;
  onScanJava: () => void;
  onOpenGameDir: () => void;
  onOpenConfigDir: () => void;
}

export function SettingsView({
  settings,
  system,
  javaList,
  javaScanning,
  javaRequired,
  onSave,
  onScanJava,
  onOpenGameDir,
  onOpenConfigDir,
}: SettingsViewProps) {
  const { t, language } = useI18n();
  const [draft, setDraft] = useState<Settings>(settings);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    setDraft(settings);
  }, [settings]);

  const update = <K extends keyof Settings>(key: K, value: Settings[K]) =>
    setDraft((current) => ({ ...current, [key]: value }));

  const memoryCeiling = Math.max(2048, Math.round(system.totalMemoryMb / 128) * 128);
  const fillPercent = (value: number, max: number) => `${Math.min(100, (value / max) * 100)}%`;

  const save = async () => {
    setSaving(true);
    try {
      await onSave(draft);
    } finally {
      setSaving(false);
    }
  };

  const selected =
    draft.javaPath && javaList.some((entry) => entry.path === draft.javaPath)
      ? draft.javaPath
      : javaList[0]?.path ?? "";

  return (
    <>
      <section className="card">
        <div className="card__head">
          <span className="card__title">{t("settings.theme")}</span>
          <span className="card__hint">{t("settings.themeHint")}</span>
        </div>
        <div className="theme-grid" role="group">
          {THEME_IDS.map((id) => (
            <button
              key={id}
              type="button"
              className={`theme-card${draft.theme === id ? " theme-card--active" : ""}`}
              aria-pressed={draft.theme === id}
              onClick={() => {
                // Preview immediately; the choice is saved with the other settings.
                document.documentElement.dataset.theme = id;
                update("theme", id);
              }}
            >
              <span className={`theme-card__swatch theme-card__swatch--${id}`} aria-hidden="true">
                <span className="theme-card__bar" />
                <span className="theme-card__dot" />
              </span>
              <span className="theme-card__name">{t(`theme.${id}` as TranslationKey)}</span>
            </button>
          ))}
        </div>
      </section>

      <section className="card">
        <div className="card__head">
          <span className="card__title">{t("settings.graphics")}</span>
          <span className="card__hint">{t("settings.graphicsHint")}</span>
        </div>
        <div className="perf-grid" role="group">
          {(["full", "lite"] as const).map((mode) => (
            <button
              key={mode}
              type="button"
              className={`perf-card${draft.uiPerformance === mode ? " perf-card--active" : ""}`}
              aria-pressed={draft.uiPerformance === mode}
              onClick={() => {
                document.documentElement.dataset.perf = mode;
                update("uiPerformance", mode);
              }}
            >
              <span className="perf-card__name">{t(`settings.perf.${mode}` as TranslationKey)}</span>
              <span className="perf-card__hint">{t(`settings.perf.${mode}Hint` as TranslationKey)}</span>
            </button>
          ))}
        </div>
        <label className="switch-row">
          <span className="switch-row__text">
            <span className="switch-row__label">{t("settings.smoothScroll")}</span>
            <span className="switch-row__hint">{t("settings.smoothScrollHint")}</span>
          </span>
          <input
            type="checkbox"
            className="switch"
            checked={draft.smoothScroll}
            onChange={(event) => update("smoothScroll", event.target.checked)}
          />
        </label>
      </section>

      <section className="card">
        <div className="card__head">
          <span className="card__title">{t("settings.language")}</span>
          <span className="card__hint">{t("settings.languageHint")}</span>
        </div>
        <div className="segmented" role="group">
          {LANGUAGES.map((entry) => (
            <button
              key={entry.code}
              type="button"
              aria-pressed={draft.language === entry.code}
              onClick={() => update("language", entry.code as Language)}
            >
              {entry.native}
            </button>
          ))}
        </div>
      </section>

      <section className="card">
        <div className="card__head">
          <span className="card__title">{t("settings.memory")}</span>
          <span className="card__hint">
            {t("settings.memoryHint", { used: draft.ramMaxMb, total: system.totalMemoryMb })}
          </span>
        </div>

        <div className="field">
          <div className="field__row">
            <span className="field__label" style={{ flex: 1 }}>
              {t("settings.memoryMin")}
            </span>
            <span className="range-value num">{draft.ramMinMb} MB</span>
          </div>
          <input
            className="range"
            type="range"
            min={256}
            max={memoryCeiling}
            step={128}
            value={draft.ramMinMb}
            style={{ ["--fill" as string]: fillPercent(draft.ramMinMb, memoryCeiling) }}
            onChange={(event) => {
              const value = Number(event.target.value);
              setDraft((current) => ({
                ...current,
                ramMinMb: value,
                ramMaxMb: Math.max(current.ramMaxMb, value),
              }));
            }}
          />
        </div>

        <div className="field">
          <div className="field__row">
            <span className="field__label" style={{ flex: 1 }}>
              {t("settings.memoryMax")}
            </span>
            <span className="range-value num">{draft.ramMaxMb} MB</span>
          </div>
          <input
            className="range"
            type="range"
            min={512}
            max={memoryCeiling}
            step={128}
            value={draft.ramMaxMb}
            style={{ ["--fill" as string]: fillPercent(draft.ramMaxMb, memoryCeiling) }}
            onChange={(event) => {
              const value = Number(event.target.value);
              setDraft((current) => ({
                ...current,
                ramMaxMb: value,
                ramMinMb: Math.min(current.ramMinMb, value),
              }));
            }}
          />
        </div>
      </section>

      <section className="card">
        <div className="card__head">
          <span className="card__title">{t("settings.java")}</span>
          <span className="card__hint">{t("settings.javaRequirement", { major: javaRequired })}</span>
          <button
            type="button"
            className="button button--sm"
            style={{ marginInlineStart: "auto" }}
            onClick={onScanJava}
            disabled={javaScanning}
          >
            {javaScanning ? <span className="spinner" /> : <IconRefresh size={14} />}
            {javaScanning ? t("settings.javaScanning") : t("settings.javaDetect")}
          </button>
        </div>

        <div className="field">
          <span className="field__label">{t("settings.onPlay")}</span>
          <select
            className="select"
            value={draft.onPlay}
            onChange={(event) => update("onPlay", event.target.value as Settings["onPlay"])}
          >
            <option value="minimize">{t("settings.onPlayMinimize")}</option>
            <option value="close">{t("settings.onPlayClose")}</option>
            <option value="stay">{t("settings.onPlayStay")}</option>
          </select>
          <span className="field__hint">{t("settings.onPlayHint")}</span>
        </div>

        <div className="field">
          <span className="field__label">{t("settings.javaPath")}</span>
          <div className="field__row">
            <input
              className="input"
              value={draft.javaPath ?? ""}
              placeholder={t("settings.javaAutomatic")}
              onChange={(event) =>
                update("javaPath", event.target.value.trim() === "" ? null : event.target.value)
              }
            />
          </div>
          <span className="field__hint">{t("settings.javaPathHint")}</span>
        </div>

        <div className="field">
          {javaList.length === 0 ? (
            <span className="field__hint">{javaScanning ? t("common.loading") : t("settings.javaNone")}</span>
          ) : (
            <div className="list">
              {javaList.map((entry) => (
                <div
                  key={entry.path}
                  className={`java-row${entry.path === selected ? " java-row--selected" : ""}`}
                >
                  <div className="java-row__top">
                    <span className="java-row__version">
                      {t("settings.javaVersion", { major: entry.major, vendor: entry.vendor })}
                    </span>
                    <span
                      className={`badge badge--${entry.meetsRequirement ? "success" : "danger"}`}
                    >
                      {entry.meetsRequirement
                        ? t("settings.javaCompatible")
                        : t("settings.javaIncompatible")}
                    </span>
                    <span className="badge badge--muted">{entry.source}</span>
                    <button
                      type="button"
                      className="button button--sm"
                      style={{ marginInlineStart: "auto" }}
                      onClick={() => update("javaPath", entry.path)}
                    >
                      {entry.path === selected ? <IconCheck size={14} /> : null}
                      {t("settings.javaUse")}
                    </button>
                  </div>
                  <span className="java-row__path">{entry.path}</span>
                  <span className="field__hint">
                    {entry.version} · {entry.architecture} · {entry.is64Bit ? "64-bit" : "32-bit"}
                  </span>
                </div>
              ))}
            </div>
          )}
        </div>
      </section>

      <section className="card">
        <div className="card__head">
          <span className="card__title">{t("settings.downloads")}</span>
        </div>

        <div className="field">
          <div className="field__row">
            <span className="field__label" style={{ flex: 1 }}>
              {t("settings.concurrency")}
            </span>
            <span className="range-value num">{draft.downloadConcurrency}</span>
          </div>
          <input
            className="range"
            type="range"
            min={1}
            max={32}
            step={1}
            value={draft.downloadConcurrency}
            style={{ ["--fill" as string]: `${(draft.downloadConcurrency / 32) * 100}%` }}
            onChange={(event) => update("downloadConcurrency", Number(event.target.value))}
          />
          <span className="field__hint">{t("settings.concurrencyHint")}</span>
        </div>

        <div className="field">
          <span className="field__label">{t("settings.jvmArgs")}</span>
          <textarea
            className="textarea"
            value={draft.jvmArgs}
            placeholder="-XX:+UseG1GC"
            onChange={(event) => update("jvmArgs", event.target.value)}
          />
          <span className="field__hint">{t("settings.jvmArgsHint")}</span>
        </div>
      </section>

      <section className="card">
        <div className="card__head">
          <span className="card__title">{t("settings.curseforgeKey")}</span>
          <span className="card__hint">{t("settings.curseforgeKeyHint")}</span>
        </div>
        <div className="field">
          <input
            className="input"
            type="password"
            autoComplete="off"
            spellCheck={false}
            value={draft.curseforgeApiKey}
            onChange={(event) => update("curseforgeApiKey", event.target.value)}
          />
        </div>
      </section>

      <section className="card">
        <div className="card__head">
          <span className="card__title">{t("settings.gameDir")}</span>
          <span className="card__hint">{t("settings.gameDirHint")}</span>
        </div>
        <div className="field">
          <div className="field__row">
            <input
              className="input"
              value={draft.gameDir}
              onChange={(event) => update("gameDir", event.target.value)}
            />
            <button type="button" className="button button--sm" onClick={onOpenGameDir}>
              <IconFolder size={14} />
              {t("home.openFolder")}
            </button>
          </div>
        </div>
        <div className="field">
          <span className="field__label">{t("settings.reset")}</span>
          <div className="field__row">
            <input className="input" readOnly value={system.defaultGameDir} />
            <button
              type="button"
              className="button button--sm"
              onClick={() => update("gameDir", system.defaultGameDir)}
            >
              {t("settings.reset")}
            </button>
          </div>
        </div>
      </section>

      <section className="card">
        <div className="card__head">
          <span className="card__title">{t("settings.system")}</span>
        </div>
        <div className="about-grid">
          <div className="about-tile">
            <span className="about-tile__label">{t("settings.system")}</span>
            <span className="about-tile__value">
              {t("settings.systemInfo", {
                os: system.os,
                arch: system.arch,
                cores: system.cpuCount,
              })}
            </span>
          </div>
          <div className="about-tile">
            <span className="about-tile__label">{t("settings.configDir")}</span>
            <span className="about-tile__value" style={{ fontSize: 12 }}>
              {system.configDir}
            </span>
            <button type="button" className="button button--ghost button--sm" onClick={onOpenConfigDir}>
              {t("home.openFolder")}
            </button>
          </div>
          <div className="about-tile">
            <span className="about-tile__label">{t("about.version")}</span>
            <span className="about-tile__value">{system.appVersion}</span>
          </div>
        </div>
      </section>

      <div className="toolbar">
        <button type="button" className="button button--primary" onClick={save} disabled={saving}>
          {saving ? <span className="spinner" /> : <IconCheck size={15} />}
          {t("settings.save")}
        </button>
        <button
          type="button"
          className="button"
          onClick={() => setDraft(settings)}
          disabled={saving}
        >
          {t("settings.reset")}
        </button>
        <span className="badge badge--accent">{language.toUpperCase()}</span>
      </div>
    </>
  );
}
