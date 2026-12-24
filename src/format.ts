import type { Language } from "./i18n";

export function formatBytes(bytes: number, language: Language = "en"): string {
  if (!Number.isFinite(bytes) || bytes <= 0) {
    return language === "fa" ? "۰" : "0 B";
  }
  const units = ["B", "KB", "MB", "GB", "TB"];
  const exponent = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1);
  const value = bytes / 1024 ** exponent;
  const digits = value >= 100 || exponent === 0 ? 0 : 1;
  const text = `${value.toFixed(digits)} ${units[exponent]}`;
  return language === "fa" ? toPersianDigits(text) : text;
}

export function formatDate(iso: string, language: Language = "en"): string {
  if (!iso) {
    return "—";
  }
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) {
    return iso;
  }
  const options: Intl.DateTimeFormatOptions = {
    year: "numeric",
    month: "short",
    day: "numeric",
  };
  try {
    return new Intl.DateTimeFormat(language === "fa" ? "fa-IR" : "en-US", options).format(date);
  } catch {
    return date.toISOString().slice(0, 10);
  }
}

export function toPersianDigits(input: string | number): string {
  return String(input).replace(/\d/g, (digit) => "۰۱۲۳۴۵۶۷۸۹"[Number(digit)]);
}

export function formatTime(date: Date): string {
  return date.toLocaleTimeString("en-GB", { hour12: false });
}

export function classNames(...values: Array<string | false | null | undefined>): string {
  return values.filter(Boolean).join(" ");
}
