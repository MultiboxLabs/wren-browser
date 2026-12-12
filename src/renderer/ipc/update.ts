/** Where an update of Wren is. "none": nothing to show; "available": found, to download; "ready": downloaded, to install as the app restarts or quits. */
export type UpdatePhase = "none" | "available" | "downloading" | "ready";

/** The update, as the window's card shows it. */
export type UpdateShown = {
  phase: UpdatePhase;
  /** The new version, from "available" on. */
  version: string | null;
  /** "downloading": done so far, from 0 to 1, or null while it is not known. */
  progress: number | null;
  /** The version just installed, until `dismiss`. */
  installed: string | null;
};

/** Settings also shows checks and downloads the sidebar keeps out of sight. */
export type UpdateInfo = {
  current: string;
  /** Null when this build has no updater. */
  status:
    | null
    | { phase: "idle" | "checking" | "upToDate" | "failed" }
    | { phase: "available" | "ready"; version: string }
    | { phase: "downloading"; version: string; progress: number | null };
};

export const updates = {
  info: () => wren.invoke<UpdateInfo>("update.info"),
  onInfoChanged: (listener: (info: UpdateInfo) => void) => wren.on<UpdateInfo>("update.infoChanged", listener),
  check: () => wren.invoke<null>("update.check"),
  /** `sweep`: the window opened with the app on a version just installed, and plays what it shows of it, once. */
  state: () => wren.invoke<UpdateShown & { sweep: boolean }>("update.state"),
  onChanged: (listener: (shown: UpdateShown) => void) => wren.on<UpdateShown>("update.changed", listener),
  /** Check for Updates… found an update: the card opens on it. */
  onOpen: (listener: () => void) => wren.on<null>("update.open", listener),
  /** "available": downloads it. */
  download: () => wren.invoke<null>("update.download"),
  /** "ready": quits, installs it and opens the app again, keeping the session. A page may hold the quit back. */
  restart: () => wren.invoke<null>("update.restart"),
  /** Done with the version just installed: its card goes, in every window. */
  dismiss: () => wren.invoke<null>("update.dismiss")
};
