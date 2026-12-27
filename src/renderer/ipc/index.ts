// The renderer's side of the calls the main process answers, gathered here so
// pages import from "ipc" alone: client.ts, which is generated from
// src/main/ipc/, and what the pages need around it. Where a file here has an
// object of the client's own name, pages get the file's.

export * from "./client";
export * from "./follow";
export * from "./icons";
export * from "./link";
export { omnibox } from "./omnibox";
export * from "./onboarding";
export * from "./perf";
export { perf } from "./perf";
export * from "./tab-page";
