// A download's row: its thumbnail, or its progress while it runs; its name;
// and a line under it, which the list it is in says. A click opens a file
// that is done, a drag takes that file to another app, and a right-click
// shows its menu. Its buttons are what may be done to it now: cancel while
// it runs, resume once paused, retry once failed, and keep or discard a file
// Chrome warns of.

import { Check, File, Play, RotateCw, Trash2, X } from "lucide-react";
import { motion } from "motion/react";
import { type Download, type DownloadAction, downloads } from "@/ipc";
import { Button } from "@/components/ui/button";
import { Glyph, type Icon } from "@/components/ui/glyph";
import { press } from "@/components/ui/press";
import { isRunning, useDownloadThumbnail } from "@/stores/downloads";
import { cn } from "@/utils/cn";
import { strings } from "@/strings";
import { ProgressRing } from "./progress-ring";
import { logFailure } from "@/utils/log";

export function DownloadRow({
  download,
  line,
  selected = false,
  onMenu,
  onDrag
}: {
  download: Download;
  /** The line under its name: its status, or else what the list says of it. */
  line: string;
  /** Chosen, as the one the Library was opened at. */
  selected?: boolean;
  /** Its menu opened; the promise settles as it closes. */
  onMenu?: (closed: Promise<unknown>) => void;
  /** Its file is dragged; the promise settles as the drag ends. */
  onDrag?: (over: Promise<unknown>) => void;
}) {
  const can = (action: DownloadAction) => download.actions.includes(action);
  const perform = (action: DownloadAction) => void downloads.perform(download.id, action).catch(logFailure);
  const hasFile = download.status === "done" && !download.fileRemoved;
  // Over, with no file to open.
  const gone = !isRunning(download) && !hasFile;
  return (
    // Around the row, as Motion keeps a motion element's drag handlers for its own.
    <div
      className="shrink-0"
      draggable={hasFile || undefined}
      onDragStart={(event) => {
        // The app drags the file itself, so other apps get it and not a part of the page.
        event.preventDefault();
        // As the browser says of its own drags, so the row is let go: the drag takes the release.
        event.target.dispatchEvent(new PointerEvent("pointercancel", { bubbles: true, isPrimary: true }));
        const over = downloads.drag(download.id).catch(logFailure);
        onDrag?.(over);
      }}
    >
      <motion.div
        {...press(0.985)}
        role="button"
        tabIndex={-1}
        onClick={() => can("open") && perform("open")}
        onContextMenu={(event) => {
          event.preventDefault();
          const closed = downloads.menu(download.id, event.clientX, event.clientY).catch(logFailure);
          onMenu?.(closed);
        }}
        data-download={download.id}
        className={cn(
          "no-drag group flex h-13 shrink-0 items-center gap-3 rounded-row pr-1.5 pl-1.5",
          selected ? "bg-selected" : "hover:bg-hover"
        )}
      >
        <Thumbnail download={download} />
        <span className={cn("flex min-w-0 flex-1 flex-col gap-0.5", gone && "opacity-70")}>
          <span className="truncate">{download.name}</span>
          <span
            className={cn(
              "truncate text-subtitle tabular-nums",
              download.warning === "dangerous" ? "text-danger" : "text-fg-2"
            )}
          >
            {line}
          </span>
        </span>
        <span className="flex shrink-0 items-center gap-0.5">
          {can("keep") && (
            <RowButton icon={Check} label={strings.downloads.actions.keep} onPress={() => perform("keep")} />
          )}
          {can("discard") && (
            <RowButton icon={Trash2} label={strings.downloads.actions.discard} onPress={() => perform("discard")} />
          )}
          {can("resume") && (
            <RowButton icon={Play} label={strings.downloads.actions.resume} onPress={() => perform("resume")} />
          )}
          {can("retry") && (
            <RowButton icon={RotateCw} label={strings.downloads.actions.tryAgain} onPress={() => perform("retry")} />
          )}
          {can("cancel") && (
            <RowButton icon={X} label={strings.downloads.actions.cancel} onPress={() => perform("cancel")} />
          )}
        </span>
      </motion.div>
    </div>
  );
}

// What stands for the file: its progress while it runs, or else its
// thumbnail, or its type's icon.
function Thumbnail({ download }: { download: Download }) {
  const url = useDownloadThumbnail(download);
  const known = download.total > 0 ? download.received / download.total : null;
  return (
    <span className="grid size-10 shrink-0 place-items-center">
      {isRunning(download) ? (
        // Paused, it stands still, though its size is not known.
        <ProgressRing fraction={known ?? (download.paused ? 0 : null)} size={28} />
      ) : url ? (
        <img src={url} alt="" draggable={false} className="max-h-10 max-w-10 object-contain" />
      ) : (
        url === null && <Glyph icon={File} size={26} weight="light" className="glyph-2" />
      )}
    </span>
  );
}

function RowButton({ icon, label, onPress }: { icon: Icon; label: string; onPress: () => void }) {
  return (
    <Button
      icon={icon}
      iconSize={14}
      label={label}
      // The row's own press and click are not this one's.
      onPointerDown={(event) => event.stopPropagation()}
      onClick={(event) => {
        event.stopPropagation();
        onPress();
      }}
      className="size-6"
    />
  );
}
