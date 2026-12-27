// The relayed tab pages' side of IPC calls carried over Wren Components
// (tab-link.ts). Generated from `transport: relay(...)` and
// `transport: webview + relay(...)` declarations in src/main/ipc/ by
// scripts/generate/ipc.ts: change it there, and run `bun run codegen:ipc`.

import { migrateCalls } from "./client";
import { relayed } from "./tab-link";

const link = relayed();

/** Relayed IPC calls for `wren://` pages running inside browser tabs. */
export const relay = {
  migrate: migrateCalls(link)
};
