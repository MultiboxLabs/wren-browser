// The buttons of the extensions: one shown in the address field, or atop the
// page, and one in page info's popover.

import { Pin, Puzzle } from "lucide-react";
import { motion } from "motion/react";
import { Button } from "@/components/ui/button/button";
import { Glyph } from "@/components/ui/glyph";
import { Tooltip } from "@/components/ui/tooltip/tooltip";
import { type ExtensionAction, extensions, iconUrl } from "@/ipc";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { press } from "@/utils/press";
import { Anchor } from "./anchor";

/**
 * A shown extension's button, in the field and atop the page: a click
 * runs it, as in Chrome's toolbar, and a right click is Chromium's menu for
 * it, where it is unpinned. One only popped out leaves as its popup closes.
 * `marked`: it carries the mark its popup hangs off.
 */
export function PinnedAction({
  action,
  marked,
  showing
}: {
  action: ExtensionAction;
  marked: boolean;
  showing: boolean;
}) {
  return (
    <Anchor name={marked ? `extension:${action.id}` : null}>
      <Button
        label={action.name}
        shape="square"
        pressed={showing}
        onClick={() => extensions.click(action.id)}
        onContextMenu={(event) => {
          event.preventDefault();
          extensions.menu(action.id);
        }}
      >
        <ExtensionIcon action={action} />
      </Button>
    </Anchor>
  );
}

/**
 * An extension: a click runs it, its popup below the page info button (or
 * its own, if pinned), and a right click is Chromium's menu for it. Its pin
 * is a button of its own at its corner: shown while it is pinned, faintly
 * while the pointer is over an unpinned one; a click pins or unpins it.
 */
export function ExtensionTile({ action, onRun }: { action: ExtensionAction; onRun: () => void }) {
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
            "absolute -right-1 -bottom-1 grid size-4 place-items-center rounded-full bg-inverse text-on-inverse shadow-(--surface-drop-small) transition-opacity duration-fade ease-out",
            !pinned && "opacity-0 group-hover/extension:opacity-40 hover:opacity-70!"
          )}
        >
          <Glyph icon={Pin} size={9} fill="currentColor" className="rotate-45" />
        </motion.button>
      </Tooltip>
    </div>
  );
}

/** An extension's icon as Chrome draws its button, badge and all; a puzzle piece while it has none. */
function ExtensionIcon({ action }: { action: ExtensionAction }) {
  return action.icon ? (
    <img src={iconUrl(action.icon)} alt="" className="size-7" />
  ) : (
    <span className="grid glyph-2">
      <Glyph icon={Puzzle} size={16} />
    </span>
  );
}
