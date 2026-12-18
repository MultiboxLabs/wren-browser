import type { IpcMenuAt, Site, SitePermission, SiteSecurity } from "./types.generated";

export type { Site, SitePermission, SiteSecurity };

export const site = {
  /** Null before the active tab has shown a page. */
  state: () => wren.invoke<Site | null>("site.state"),
  onState: (listener: (site: Site | null) => void) => wren.on<Site | null>("site.state", listener),
  /** A permission's menu at a point in the page; the app sets what is chosen, then answers with it. */
  permissionMenu: (id: string, x: number, y: number) =>
    wren.invoke<string | null>("site.permissionMenu", { id, x, y } satisfies IpcMenuAt<string>),
  /** The site's other settings (Chromium's pages and dialogs for it), as `permissionMenu`. */
  menu: (x: number, y: number) => wren.invoke<string | null>("site.menu", { id: null, x, y } satisfies IpcMenuAt<null>),
  /** Chromium's certificate viewer, for a connection with one. */
  certificate: () => wren.invoke<null>("site.certificate"),
  /** Reloads the page, for the changes made to apply. */
  reload: () => wren.invoke<null>("site.reload")
};
