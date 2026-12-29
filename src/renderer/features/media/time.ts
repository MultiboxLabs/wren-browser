// The time on a card's position line (position.tsx): where the media is, and how
// a clock shows it.

import type { HeardMedia } from "@/stores/media";
import { clamp } from "@/utils/clamp";

/** `ms` as a clock shows it, in whole seconds: "3:07", or "1:02:09" from an hour. */
export function clock(ms: number) {
  const seconds = Math.floor(ms / 1000);
  const [hours, minutes] = [Math.floor(seconds / 3600), Math.floor(seconds / 60) % 60];
  const two = (value: number) => String(value).padStart(2, "0");
  return hours > 0 ? `${hours}:${two(minutes)}:${two(seconds % 60)}` : `${minutes}:${two(seconds % 60)}`;
}

/** Where the media is at `now`, in milliseconds from its start; null if that isn't known. */
export function positionAt({ position, heardAt }: Pick<HeardMedia, "position" | "heardAt">, now: number) {
  if (!position) return null;
  return clamp(position.at + position.rate * (now - heardAt), 0, position.duration);
}
