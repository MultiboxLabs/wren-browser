// The renderer's side of the calls the main process answers, gathered here so
// pages import from "ipc" alone: client.ts, which is generated from
// src/main/ipc/, and what the pages need around it.

export * from "./client";
export * from "./follow";
export * from "./icons";
export * from "./link";
export * from "./onboarding";
export * from "./tab-link";
