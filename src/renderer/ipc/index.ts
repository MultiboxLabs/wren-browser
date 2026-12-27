// The renderer's WebView IPC barrel: re-exports native WebView calls from
// `client.ts` (generated from src/main/ipc/) plus shared helpers. Relayed
// `wren://` tab pages import `{ relay }` explicitly from `@/ipc/relay`.

export * from "./client";
export * from "./follow";
export * from "./icons";
export * from "./link";
