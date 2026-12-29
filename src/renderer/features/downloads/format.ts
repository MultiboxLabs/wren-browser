// How a download is put in words: when it ended ("2 hours ago"), how far it
// has come ("1.50/10.74 GB · 7m 20s"), what stopped it, and what it is and
// where it came from ("PDF document from example.com").

import type { Download } from "@/ipc";
import { isRunning } from "@/stores/downloads";
import { strings } from "@/strings";

const relative = new Intl.RelativeTimeFormat(undefined, { numeric: "auto" });
const counted = new Intl.RelativeTimeFormat(undefined, { numeric: "always" });

// The spans a heading groups by, past yesterday, in days.
const SPANS: [Intl.RelativeTimeFormatUnit, number][] = [
  ["year", 365],
  ["month", 30],
  ["week", 7],
  ["day", 1]
];

/**
 * How long ago the day `time` is in was, as a heading over the downloads of
 * that span: "Today", "Yesterday", "3 days ago", "2 weeks ago", "1 month ago".
 */
export function ageHeading(time: number, now: number) {
  const day = new Date(time);
  day.setHours(0, 0, 0, 0);
  const today = new Date(now);
  today.setHours(0, 0, 0, 0);
  const days = Math.max(0, Math.round((today.getTime() - day.getTime()) / (24 * 60 * 60 * 1000)));
  const [unit, length] = SPANS.find(([, length]) => days >= length) ?? ["day", 1];
  // In days, "today" and "yesterday"; past them, in numbers.
  const text = (days <= 1 ? relative : counted).format(-Math.floor(days / length), unit);
  return text.charAt(0).toLocaleUpperCase() + text.slice(1);
}

// Bytes as a file manager counts them, in thousands.
const BYTE_UNITS = [
  strings.downloads.units.bytes,
  strings.downloads.units.kilobytes,
  strings.downloads.units.megabytes,
  strings.downloads.units.gigabytes,
  strings.downloads.units.terabytes
];

// The unit to say `bytes` in, and how many decimals it takes.
function unitOf(bytes: number) {
  const last = BYTE_UNITS.length - 1;
  const decimalsOf = (power: number) => (power >= 3 ? 2 : power === 2 ? 1 : 0);
  const power = bytes < 1000 ? 0 : Math.min(last, Math.floor(Math.log10(bytes) / 3));
  // What would round up to a thousand of a unit is one of the next.
  const full = power < last && Number((bytes / 1000 ** power).toFixed(decimalsOf(power))) >= 1000;
  const shown = full ? power + 1 : power;
  return { power: shown, decimals: decimalsOf(shown) };
}

function inUnit(bytes: number, { power, decimals }: ReturnType<typeof unitOf>) {
  return (bytes / 1000 ** power).toLocaleString(undefined, {
    minimumFractionDigits: decimals,
    maximumFractionDigits: decimals
  });
}

// A size: "10.74 GB".
function size(bytes: number) {
  const unit = unitOf(bytes);
  return strings.downloads.units.size({ size: inUnit(bytes, unit), unit: BYTE_UNITS[unit.power] });
}

/** How far it has come: "1.50/10.74 GB", both in the total's unit; or what it has, without a total. */
export function progress(received: number, total: number) {
  if (total <= 0) return size(received);
  const unit = unitOf(total);
  return strings.downloads.units.progress({
    received: inUnit(received, unit),
    total: inUnit(total, unit),
    unit: BYTE_UNITS[unit.power]
  });
}

/** The time left: "7m 20s", "2h 5m", "40s". */
export function timeLeft(seconds: number) {
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const rest = Math.floor(seconds % 60);
  if (hours > 0) return strings.downloads.timeLeft.hours({ hours, minutes });
  if (minutes > 0) return strings.downloads.timeLeft.minutes({ minutes, seconds: rest });
  return strings.downloads.timeLeft.seconds({ seconds: rest });
}

const FAILURES: Record<Download["failure"], string> = {
  none: strings.downloads.failures.failed,
  file: strings.downloads.failures.file,
  network: strings.downloads.failures.network,
  server: strings.downloads.failures.server,
  blocked: strings.downloads.failures.blocked,
  crash: strings.downloads.failures.interrupted
};

/**
 * What a download's line under its name must say first: Chrome's warning,
 * how far it has come, or why it stopped. Null for one that is done and
 * whose file is there, which the line says something else of.
 */
export function statusLine(download: Download) {
  const { status, paused, received, total, secondsLeft, warning, warningText, failure, fileRemoved } = download;
  if (warning !== "none" && warningText) return warningText;
  if (isRunning(download)) {
    const parts = [progress(received, total)];
    if (paused) parts.unshift(strings.downloads.status.paused);
    else if (secondsLeft !== null) parts.push(timeLeft(secondsLeft));
    return parts.join(" · ");
  }
  if (status === "failed") return FAILURES[failure];
  if (status === "cancelled") return strings.downloads.status.cancelled;
  if (fileRemoved) return strings.downloads.status.fileRemoved;
  return null;
}

/** What it is, and where it came from: "PDF document from example.com", or either alone. */
export function origin(download: Download) {
  const kind = download.kind || strings.downloads.status.document;
  const site = siteOf(download.url);
  return site ? strings.downloads.status.origin({ kind, site }) : kind;
}

/**
 * The site it came from: its host, without "www."; a blob's, its page's.
 * "" for one with none, such as a data URL.
 */
export function siteOf(url: string) {
  try {
    const { protocol, pathname, hostname } = new URL(url);
    if (protocol === "blob:") return siteOf(pathname);
    return hostname.replace(/^www\./, "");
  } catch {
    return "";
  }
}
