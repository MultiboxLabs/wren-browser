// The page info button, and the popover it opens: what can be done with the
// page, the extensions, the site's permissions, and how its connection
// stands. While the page asks for permissions, the popover is the prompt for
// them instead (permission-prompt.tsx). What it shows is Chromium's, for the
// active tab; every change goes back to it. The button is in the address
// field, atop the sidebar or the page, and in a Mini Wren's toolbar
// (pages/ui/mini-wren.tsx), where the popover has what a Mini Wren has.

import { Check, Ellipsis, Link, Lock, Pin, Plus, Puzzle, RotateCw, Shield, TriangleAlert } from "lucide-react";
import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { type ReactNode, useEffect, useRef, useState } from "react";
import { InsecureIcon, PageInfoIcon } from "@/components/icons/icons";
import { type SidePanelId, sidePanels } from "@/components/tab-view/side-panel";
import { Anchor } from "@/components/ui/anchor";
import { Button } from "@/components/ui/button";
import { Glyph, type Icon } from "@/components/ui/glyph";
import { Popover } from "@/components/ui/popover";
import { press } from "@/components/ui/press";
import { Tooltip } from "@/components/ui/tooltip";
import {
  browser,
  type ExtensionAction,
  extensions,
  iconUrl,
  permission,
  type PermissionPrompt,
  type Site,
  sidePanel,
  site,
  type SitePermission
} from "@/ipc";
import { usePermissionPrompt, useShowing, useSidePanel, useSite } from "@/state/browser";
import type { Tab } from "@/state/space";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { logFailure } from "@/utils/log";
import { EASE_LEAVE, scaleTo } from "@/utils/motion";
import { isNewTab } from "@/utils/url";
import { permissionIcon } from "./permission-icons";
import { PermissionPromptContent } from "./permission-prompt";

/** Where the Extensions section's add button goes. */
const STORE = "https://chromewebstore.google.com";

/** The side panels the popover's first row opens and closes. */
const quickPanels: SidePanelId[] = ["ReadingList", "Bookmarks", "ReadAnything"];

/**
 * The page info button, which the site's bubbles hang off (its mark is
 * "page-info") while it is `marked`, and which opens the popover.
 * `miniWren`: in a Mini Wren's toolbar, its popover has what a Mini Wren
 * has. `className` and
 * `iconSize`: the button's own.
 */
export function PageInfoButton({
  tab,
  actions = [],
  miniWren = false,
  marked = true,
  className,
  iconSize = 18
}: {
  tab?: Tab;
  actions?: ExtensionAction[];
  miniWren?: boolean;
  /** It carries the mark: false for a copy of it the bubbles don't hang off. */
  marked?: boolean;
  className?: string;
  iconSize?: number;
}) {
  const site = useSite();
  // A button is pressed while what it opens is open: the popover, or one
  // of Chromium's bubbles hanging off its mark.
  const showing = useShowing();
  const [open, setOpen] = useState(false);
  // A bubble of Chromium's that opens below the button closes the popover.
  const anchored = marked && showing.includes("page-info");
  if (anchored && open) setOpen(false);
  // The page's request for permissions, which the popover shows in place of
  // page info while it is open. It stays on a press elsewhere, for want of
  // anything else to bring it back. Escape and a press on the button close
  // it with no answer, as a press closes Chromium's bubble. A quiet request
  // is only a dot on the button, and a press asks for its full prompt.
  const shown = usePermissionPrompt();
  const prompt = marked ? shown : null;
  const asking = prompt !== null && !prompt.quiet;
  const quiet = prompt !== null && prompt.quiet;
  if (asking && open) setOpen(false);
  // The prompt the popover last showed, which it keeps as it goes, so it
  // fades out as the prompt and not as page info. Page info opened puts it
  // back.
  const [last, setLast] = useState<PermissionPrompt | null>(null);
  if (asking && prompt !== last) setLast(prompt);
  if (open && last) setLast(null);
  const promptShown = asking ? prompt : open ? null : last;
  // A press on the button while Chromium's bubble is open closes the bubble
  // (Wren does), and must not open the popover in its place, though the
  // bubble is gone by the time of the click.
  const pressedAnchored = useRef(false);
  return (
    <Anchor name={marked ? "page-info" : null}>
      <Popover
        open={asking || open}
        onOpenChange={(next) => {
          if (asking) {
            if (!next) permission.answer(prompt.id, "dismiss").catch(logFailure);
          } else if (quiet && next) {
            permission.showFull(prompt.id).catch(logFailure);
          } else {
            setOpen(next && !pressedAnchored.current);
          }
        }}
        label={promptShown ? promptShown.title : strings.pageInfo.popover.title}
        stayOnOutsidePress={asking}
        trigger={
          <Button
            icon={PageInfoIcon}
            iconSize={iconSize}
            label={quiet ? strings.pageInfo.popover.showPermissionRequest : strings.pageInfo.popover.title}
            shape="square"
            className={cn("relative", className)}
            pressed={anchored}
            onPointerDown={() => (pressedAnchored.current = anchored)}
            onKeyDown={() => (pressedAnchored.current = anchored)}
          >
            <AnimatePresence>{quiet && <QuietDot />}</AnimatePresence>
          </Button>
        }
      >
        {promptShown ? (
          <PermissionPromptContent prompt={promptShown} />
        ) : (
          <PageInfo tab={tab} site={site} actions={actions} miniWren={miniWren} onClose={() => setOpen(false)} />
        )}
      </Popover>
    </Anchor>
  );
}

// A quiet request's dot. It pops in, small at first and a little past its
// size, so a glance elsewhere catches it, and fades as it goes: when the
// request ends, or a press opens its full prompt. With Reduced Motion it
// only fades.
function QuietDot() {
  const still = useReducedMotion();
  return (
    <motion.span
      aria-hidden
      initial={{ opacity: 0, ...scaleTo(still, 0.4) }}
      animate={{ opacity: 1, ...scaleTo(still, 1) }}
      exit={{ opacity: 0, ...scaleTo(still, 0.6), transition: { duration: 0.12, ease: EASE_LEAVE } }}
      transition={{ scale: DOT_ARRIVE, opacity: { duration: 0.1, ease: "easeOut" } }}
      className="absolute top-1 right-1 size-1.5 rounded-full bg-prominent"
    />
  );
}

const DOT_ARRIVE = { type: "spring", duration: 0.35, bounce: 0.3 } as const;

function PageInfo({
  tab,
  site: info,
  actions,
  miniWren,
  onClose
}: {
  tab?: Tab;
  site: Site | null;
  actions: ExtensionAction[];
  /**
   * In a Mini Wren, which has no side panel, and whose Browser has no
   * extensions' actions (Chromium gives them only to a tabbed window's): it
   * has neither the side panels' tiles nor the Extensions section.
   */
  miniWren: boolean;
  onClose: () => void;
}) {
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
                site.menu(box.left + 6, box.bottom + 4).then(
                  (chosen) => {
                    // The native menu gives focus back as if by the
                    // keyboard, which would ring the button.
                    button.blur();
                    if (chosen) onClose();
                  },
                  () => {}
                );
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
            className="font-medium text-fg-3 opacity-0 transition-[opacity,color] duration-150 ease-out group-focus-within/section:opacity-100 group-hover/section:opacity-100 hover:text-fg-2"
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
      onClick={() =>
        browser.copyLink().then(
          () => setCopied(true),
          () => {}
        )
      }
    />
  );
}

/** An extension's icon as Chrome draws its button, badge and all; a puzzle piece while it has none. */
export function ExtensionIcon({ action }: { action: ExtensionAction }) {
  return action.icon ? (
    <img src={iconUrl(action.icon)} alt="" className="size-7" />
  ) : (
    <span className="grid glyph-2">
      <Glyph icon={Puzzle} size={16} />
    </span>
  );
}

// An extension: a click runs it, its popup below the page info button (or
// its own, if pinned), and a right click is Chromium's menu for it. Its pin
// is a button of its own at its corner: shown while it is pinned, faintly
// while the pointer is over an unpinned one; a click pins or unpins it.
function ExtensionTile({ action, onRun }: { action: ExtensionAction; onRun: () => void }) {
  const { pinned } = action;
  return (
    <div className="group/extension relative grid">
      <Button
        variant="faint"
        shape="tile"
        label={action.name}
        onClick={() => {
          onRun();
          extensions.click(action.id);
        }}
        onContextMenu={(event) => {
          event.preventDefault();
          extensions.menu(action.id);
        }}
      >
        <ExtensionIcon action={action} />
      </Button>
      <Tooltip
        label={pinned ? strings.pageInfo.popover.unpinFromAddressField : strings.pageInfo.popover.pinToAddressField}
      >
        <motion.button
          {...press(0.85)}
          type="button"
          aria-label={pinned ? strings.pageInfo.popover.unpin : strings.pageInfo.popover.pin}
          aria-pressed={pinned}
          disabled={action.forcePinned}
          onClick={() => extensions.setPinned(action.id, !pinned)}
          className={cn(
            "absolute -right-1 -bottom-1 grid size-4 place-items-center rounded-full bg-inverse text-on-inverse shadow-(--surface-drop-small) transition-opacity duration-150 ease-out",
            !pinned && "opacity-0 group-hover/extension:opacity-40 hover:opacity-70!"
          )}
        >
          <Glyph icon={Pin} size={9} fill="currentColor" className="rotate-45" />
        </motion.button>
      </Tooltip>
    </div>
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
          () => {}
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
