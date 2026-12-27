// The relayed tab pages' side of IPC calls carried over Wren Components
// (tab-link.ts). Generated from `transport: relay(...)` and
// `transport: webview + relay(...)` declarations in src/main/ipc/ by
// scripts/generate/ipc.ts: change it there, and run `bun run codegen:ipc`.

import type { MigrateContext, MigratePlan, MigrateRun, MigrateSource, Survey } from "./client";
import { relayed } from "./tab-link";

const link = relayed();

/** Relayed IPC calls for `wren://` pages running inside browser tabs. */
export const relay = {
  migrate: {
    /** Where the page is. */
    context: () => link.invoke<MigrateContext>("migrate.context", {}),
    /**
     * The browsers installed that have a real profile, or whose profiles
     * macOS keeps from Wren, by name.
     */
    sources: () => link.invoke<Array<MigrateSource>>("migrate.sources", {}),
    /** What one of a source's profiles has. */
    survey: (source: string, profile: string) => link.invoke<Survey>("migrate.survey", { source, profile }),
    /** Starts bringing it over; it fails while another run is going. */
    start: (plan: MigratePlan) => link.invoke<MigrateRun>("migrate.start", { plan }),
    /** The run going or last finished, if there is one. */
    run: () => link.invoke<MigrateRun | null>("migrate.run", {}),
    /** The run moved on. */
    onProgress: (listener: (value: MigrateRun) => void) => link.on<MigrateRun>("migrate.progress", listener),
    /**
     * Opens the system's settings where the user lets Wren read what macOS
     * keeps from it.
     */
    openAccessSettings: () => link.invoke<null>("migrate.openAccessSettings", {})
  }
};
