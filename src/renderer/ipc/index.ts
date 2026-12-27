// The renderer's side of the calls the main process answers, gathered here so
// pages import from "ipc" alone: client.ts, which is generated from
// src/main/ipc/, and a file by hand for each part of the app not yet in it.

export * from "./analytics";
export * from "./anchors";
export * from "./client";
export * from "./downloads";
export * from "./extensions";
export * from "./follow";
export * from "./icons";
export * from "./link";
export * from "./menu";
export * from "./omnibox";
export * from "./onboarding";
export * from "./perf";
export * from "./permission";
export * from "./quit";
export * from "./side-panel";
export * from "./site";
export * from "./tab-page";
export * from "./tab-switcher";
export * from "./toast";
