// How long ago something was, as it is said ("2 hours ago").

const relative = new Intl.RelativeTimeFormat(undefined, { numeric: "auto" });
const counted = new Intl.RelativeTimeFormat(undefined, { numeric: "always" });

// The largest unit a time is said in, from seconds up.
const UNITS: [Intl.RelativeTimeFormatUnit, number][] = [
  ["year", 365 * 24 * 60 * 60],
  ["month", 30 * 24 * 60 * 60],
  ["week", 7 * 24 * 60 * 60],
  ["day", 24 * 60 * 60],
  ["hour", 60 * 60],
  ["minute", 60]
];

/**
 * `time`, relative to `now`, in its largest whole unit: "2 hours ago",
 * "yesterday", "now"; `inNumbers`, never in words: "1 day ago", "0 seconds
 * ago".
 */
export function ago(time: number, now: number, inNumbers = false) {
  const format = inNumbers ? counted : relative;
  const seconds = Math.max(0, (now - time) / 1000);
  for (const [unit, length] of UNITS) {
    if (seconds >= length) return format.format(-Math.floor(seconds / length), unit);
  }
  // -0 is in the past, "0 seconds ago", where 0 is to come, "in 0 seconds".
  return format.format(-0, "second");
}
