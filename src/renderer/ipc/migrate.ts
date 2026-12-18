// The calls that bring things over from another browser, which wren://migrate
// makes through Wren Components (tab-page.ts) and onboarding as any web view
// does (`wren`): src/main/ipc/migrate.rs is the app's side of both.

import { tabPage } from "./tab-page";
import type {
  ImportContext,
  ImportLanding,
  ImportListedExtension,
  ImportListedProfile,
  ImportListedSource,
  ImportListedSurvey,
  ImportPlan,
  ImportRunState,
  ImportThing,
  ImportThingProgress,
  ImportWrenProfile,
  MigrateSurveyArgs
} from "./types.generated";

/** A profile of the user's in Wren. */
export type WrenProfile = ImportWrenProfile;

/** Where the page is. */
export type MigrateContext = ImportContext;

/** Which Wren profile a source's profile lands in. */
export type Landing = ImportLanding;

/** One of a source's real profiles. */
export type SourceProfile = ImportListedProfile;

/** A browser installed that the user may bring their things over from. */
export type MigrateSource = ImportListedSource;

/** What may be brought over, in the order it is. */
export type Thing = ImportThing;

export const THINGS: Thing[] = ["spaces", "bookmarks", "history", "cookies", "extensions"];

/** An extension of the source's from the Chrome Web Store. */
export type StoreExtension = ImportListedExtension;

/** What a profile of a source has, of each thing; a thing it has none of is left out. */
export type Survey = ImportListedSurvey;

/** What the user chose to bring over. */
export type MigratePlan = ImportPlan;

/** How far one thing has come. */
export type ThingProgress = ImportThingProgress;

/** The run: one at a time, kept by the app, not the page. */
export type MigrateRun = ImportRunState;

/** What carries a page's calls to the app: `wren`, or `tabPage` for a page in a tab. */
type Link = {
  invoke<Answer>(call: string, args?: unknown): Promise<Answer>;
  on<Value>(event: string, listener: (value: Value) => void): () => void;
};

/** The calls, made through `link`. */
export const migrateCalls = (link: Link) => ({
  context: () => link.invoke<MigrateContext>("migrate.context"),
  /** The browsers installed that have a real profile, or whose profiles macOS keeps from Wren, by name. */
  sources: () => link.invoke<MigrateSource[]>("migrate.sources"),
  /** What one of a source's profiles has. */
  survey: (source: string, profile: string) =>
    link.invoke<Survey>("migrate.survey", { source, profile } satisfies MigrateSurveyArgs),
  /** Starts bringing it over; it fails while another run is going. */
  start: (plan: MigratePlan) => link.invoke<MigrateRun>("migrate.start", plan),
  /** The run going or last finished, if there is one. */
  run: () => link.invoke<MigrateRun | null>("migrate.run"),
  /** The run moved on. */
  onProgress: (listener: (run: MigrateRun) => void) => link.on<MigrateRun>("migrate.progress", listener),
  /** Opens the system's settings where the user lets Wren read what macOS keeps from it. */
  openAccessSettings: () => link.invoke<null>("migrate.openAccessSettings")
});

export type MigrateCalls = ReturnType<typeof migrateCalls>;

/** wren://migrate's. */
export const migrate = migrateCalls(tabPage);
