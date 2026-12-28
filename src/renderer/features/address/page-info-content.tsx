// What page info's popover shows (page-info.tsx): what can be done with the
// page, the extensions, the site's permissions, and how its connection
// stands.

import { Check, Ellipsis, Link, Lock, Plus, RotateCw, Shield, TriangleAlert } from "lucide-react";
import { type ReactNode, useEffect, useState } from "react";
import { InsecureIcon } from "@/components/icons/icons";
import { Button } from "@/components/ui/button/button";
import { Glyph, type Icon } from "@/components/ui/glyph";
import { type SidePanelId, sidePanels } from "@/features/tab-view/side-panel";
import { type BrowserTab, browser, type Site, sidePanel, site, type SitePermission } from "@/ipc";
import { useExtensionActions, useSidePanel, useSite } from "@/stores/page";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { logFailure } from "@/utils/log";
import { isNewTab } from "@/utils/url";
import { ExtensionTile } from "./extension-button";
import { permissionIcon } from "./permission-icons";

/** Where the Extensions section's add button goes. */
const STORE = "https://chromewebstore.google.com";

/** The side panels the popover's first row opens and closes. */
const quickPanels: SidePanelId[] = ["ReadingList", "Bookmarks", "ReadAnything"];

export function PageInfo({
  tab,
  miniWren,
  onClose
}: {
  tab?: BrowserTab;
  /**
   * In a Mini Wren, which has no side panel, and whose Browser has no
   * extensions' actions (Chromium gives them only to a tabbed window's): it
   * has neither the side panels' tiles nor the Extensions section.
   */
  miniWren: boolean;
  onClose: () => void;
}) {
  const info = useSite();
  const actions = useExtensionActions();
  const openPanel = useSidePanel()?.id;
  return (
    <div className="flex w-66 flex-col p-2.5">
      <div className="grid grid-cols-4 grid-rows-[40px] gap-2">
        <CopyLinkTile disabled={!tab || isNewTab(tab.url)} onCopied={onClose} />
        {!miniWren &&
          quickPanels.map((id) => {
            const panel = sidePanels.find((each) => each.id === id)!;
            const open = openPanel === id;
            return (
              <Button
                key={id}
                variant="raised"
                shape="tile"
                icon={panel.icon}
                iconSize={17}
                label={open ? strings.pageInfo.popover.closePanel({ panel: panel.label }) : panel.label}
                pressed={open}
                aria-pressed={open}
                onClick={() => {
                  onClose();
                  if (open) sidePanel.close();
                  else sidePanel.show(id);
                }}
              />
            );
          })}
      </div>

      {!miniWren && (
        <Section
          title={strings.pageInfo.popover.extensions}
          action={{
            label: strings.pageInfo.popover.manage,
            onPress: () => {
              onClose();
              browser.open("chrome://extensions");
            }
          }}
        >
          <div className="grid auto-rows-[36px] grid-cols-4 gap-2">
            {actions.map((action) => (
              <ExtensionTile key={action.id} action={action} onRun={onClose} />
            ))}
            <Button
              variant="faint"
              shape="tile"
              icon={Plus}
              iconSize={17}
              label={strings.pageInfo.popover.addExtensions}
              onClick={() => {
                onClose();
                browser.open(STORE);
              }}
            />
          </div>
        </Section>
      )}

      {info && info.permissions.length > 0 && (
        <Section title={strings.pageInfo.popover.permissions}>
          <div className="flex flex-col gap-1">
            {info.permissions.map((permission) => (
              <PermissionRow key={permission.id} permission={permission} />
            ))}
          </div>
        </Section>
      )}

      {info?.reloadNeeded && (
        <Button variant="raised" icon={RotateCw} iconSize={13} onClick={() => site.reload()} className="mt-2">
          {strings.pageInfo.popover.reloadToApply}
        </Button>
      )}

      {/* A browser page, the app's own, a file: no connection to speak of,
          and none of the site's settings. */}
      {info && info.security !== "internal" && (
        <>
          <div className="mx-0.5 mt-3 mb-1.5 h-px bg-separator" />
          <div className="flex items-center justify-between">
            <SecurityButton site={info} onClose={onClose} />
            <Button
              icon={Ellipsis}
              label={strings.pageInfo.popover.more}
              iconSize={17}
              onClick={(event) => {
                const button = event.currentTarget;
                const box = button.getBoundingClientRect();
                site.menu(box.left + 6, box.bottom + 4).then((chosen) => {
                  // The native menu gives focus back as if by the
                  // keyboard, which would ring the button.
                  button.blur();
                  if (chosen) onClose();
                }, logFailure);
              }}
            />
          </div>
        </>
      )}
    </div>
  );
}

// A heading and what is under it. A section's action (Manage) is at the
// heading's end, shown while the pointer is over the section.
function Section({
  title,
  action,
  children
}: {
  title: string;
  action?: { label: string; onPress: () => void };
  children: ReactNode;
}) {
  return (
    <section className="group/section mt-3.5 flex flex-col">
      <div className="mb-2 flex items-baseline justify-between px-0.5">
        <h2 className="font-semibold text-fg-2">{title}</h2>
        {action && (
          <button
            type="button"
            onClick={action.onPress}
            className="font-medium text-fg-3 opacity-0 transition-[opacity,color] duration-fade ease-out group-focus-within/section:opacity-100 group-hover/section:opacity-100 hover:text-fg-2"
          >
            {action.label}
          </button>
        )}
      </div>
      {children}
    </section>
  );
}

// Copies the page's address, says so for a moment, and closes the popover.
function CopyLinkTile({ disabled, onCopied }: { disabled: boolean; onCopied: () => void }) {
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(onCopied, 700);
    return () => clearTimeout(timer);
  }, [copied]);
  return (
    <Button
      variant="raised"
      shape="tile"
      icon={copied ? Check : Link}
      iconSize={17}
      label={copied ? strings.pageInfo.popover.copied : strings.pageInfo.popover.copyLink}
      disabled={disabled}
      onClick={() => browser.copyLink().then(() => setCopied(true), logFailure)}
    />
  );
}

// A permission: its circle, filled while it is allowed, its name and its
// state. A row as tall and as round as the tiles above, its circle inset
// evenly on every side. A click is its menu, below it, which sets it.
function PermissionRow({ permission }: { permission: SitePermission }) {
  const Icon = permissionIcon(permission.id);
  return (
    <Button
      shape="none"
      scale={0.985}
      disabled={permission.managed}
      onClick={(event) => {
        const row = event.currentTarget;
        const box = row.getBoundingClientRect();
        site.permissionMenu(permission.id, box.left + 6, box.bottom + 4).then(
          // As the More menu's: no ring from the focus it gives back.
          () => row.blur(),
          logFailure
        );
      }}
      className="flex h-10 items-center gap-2.5 rounded-tile p-1.5 text-left"
    >
      <span
        className={cn(
          "grid size-7 shrink-0 place-items-center rounded-full group-disabled/button:opacity-50",
          permission.allowed ? "bg-inverse text-on-inverse" : "bg-fill"
        )}
      >
        <span className={cn("grid", !permission.allowed && "glyph-1")}>
          <Glyph icon={Icon} size={14} />
        </span>
      </span>
      <span className="flex min-w-0 flex-col gap-px">
        <span className="truncate font-semibold">{permission.label}</span>
        <span className="truncate text-subtitle text-fg-3">{permission.state}</span>
      </span>
    </Button>
  );
}

/** How the connection stands, in a word, with Chrome's summary as its tooltip. */
const securityLabels: Record<
  Exclude<Site["security"], "internal">,
  { label: string; icon: Icon; warning?: boolean }
> = {
  secure: { label: strings.pageInfo.security.secure, icon: Lock },
  "not-secure": { label: strings.pageInfo.security.insecure, icon: InsecureIcon, warning: true },
  dangerous: { label: strings.pageInfo.security.dangerous, icon: TriangleAlert, warning: true },
  enterprise: { label: strings.pageInfo.security.managed, icon: Shield }
};

// Opens the certificate of a secure connection; one that is not secure has
// nothing to show, and a click only closes the popover.
function SecurityButton({ site: info, onClose }: { site: Site; onClose: () => void }) {
  if (info.security === "internal") return null;
  const { label, icon, warning } = securityLabels[info.security];
  const certificate = info.hasCertificate && !warning;
  return (
    <Button
      icon={icon}
      iconSize={14}
      iconTone={warning ? "inherit" : "dim"}
      label={info.summary || undefined}
      onClick={() => {
        onClose();
        if (certificate) site.certificate();
      }}
      // Quiet, as a status is: a fill only under the pointer.
      className={cn("font-medium", warning ? "text-danger" : "text-fg-2")}
    >
      {label}
    </Button>
  );
}
