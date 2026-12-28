// What a page that brings things over says of them (use-migrate.ts keeps
// them): what the profiles chosen have, what stands in the way of reading it,
// where the page is, and how far a run has come.

import type {
  AccessNeeded,
  MigrateContext,
  MigrateRun,
  MigrateSource,
  StoreExtension,
  Survey,
  Thing,
  ThingProgress
} from "@/ipc";

/** What may be brought over, in the order it is. */
const THINGS: Thing[] = ["spaces", "bookmarks", "history", "cookies", "extensions"];

/** What the page shows. */
export type Phase = "loading" | "incognito" | "none" | "choose" | "flying" | "landed";

/** One thing, summed over the profiles switched on: how much of it there is, unless it is `locked` and is counted only as it comes over. */
export type ThingSummary = { thing: Thing; count: number; pins?: number; locked?: boolean };

/** What keeps the source, or any of the profiles surveyed, from being read whole. */
export function accessOf(source: MigrateSource | undefined, surveys: readonly Survey[]): AccessNeeded | undefined {
  const needs = (access: AccessNeeded) => source?.access === access || surveys.some((each) => each.access === access);
  if (needs("fullDiskAccess")) return "fullDiskAccess";
  return needs("browserOpen") ? "browserOpen" : undefined;
}

/** Every store extension of the profiles surveyed, once each, by name: on if any of them has it on. */
export function storeExtensionsOf(surveys: readonly Survey[]): StoreExtension[] {
  const byId = new Map<string, StoreExtension>();
  for (const { extensions = [] } of surveys)
    for (const extension of extensions) if (!byId.get(extension.id)?.enabled) byId.set(extension.id, extension);
  return [...byId.values()].sort((a, b) => a.name.localeCompare(b.name));
}

/** What the profiles surveyed have to bring over, each thing they have any of. */
export function summariesOf(
  source: MigrateSource | undefined,
  surveys: readonly Survey[],
  extensions: readonly StoreExtension[]
): ThingSummary[] {
  return THINGS.flatMap((thing): ThingSummary[] => {
    if (thing === "spaces") {
      if (!source?.keepsSpaces) return [];
      const spaces = surveys.map((each) => each.spaces);
      if (spaces.includes("locked")) return [{ thing, count: 0, locked: true }];
      const counted = spaces.filter((each) => typeof each === "object");
      const count = counted.reduce((sum, each) => sum + each.spaces, 0);
      const pins = counted.reduce((sum, each) => sum + each.pins, 0);
      return count ? [{ thing, count, pins }] : [];
    }
    if (thing === "extensions") return extensions.length ? [{ thing, count: extensions.length }] : [];
    const count = surveys.reduce((sum, each) => sum + (each[thing] ?? 0), 0);
    return count ? [{ thing, count }] : [];
  });
}

/** What the page shows. `run` is the app's, unless it has landed and been put away. */
export function phaseOf({
  context,
  sources,
  run
}: {
  context?: MigrateContext;
  sources?: readonly MigrateSource[];
  run?: MigrateRun | null;
}): Phase {
  if (context?.incognito) return "incognito";
  if (run) return run.finished ? "landed" : "flying";
  if (!context || !sources) return "loading";
  return sources.length === 0 ? "none" : "choose";
}

/** How much of a thing has come over, from 0 to 1; one that failed is done with. */
export function shareOf({ state, done, total }: Pick<ThingProgress, "state" | "done" | "total">) {
  if (state === "landed" || state === "failed") return 1;
  return total ? Math.min(done / total, 1) : 0;
}
