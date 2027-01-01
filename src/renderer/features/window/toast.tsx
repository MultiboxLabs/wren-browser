// The window's toast, at the top right of the box it is put in, below the
// address bar atop the page if one is there (address/page-bar.tsx):
// Chromium's ("Link copied") and the app's own (⇧⌘C's) alike, which the app
// answers in place of Chromium's. Chromium decides when each goes. The zoom
// level's ("110%") is bare: text alone.

import { CircleAlert, CircleCheck, CopyPlus, Glasses, Image, Link, LoaderCircle } from "lucide-react";
import type { ReactNode } from "react";
import { Glyph, type Icon } from "@/components/ui/glyph";
import { Toast as ToastView } from "@/components/ui/toast/toast";
import { iconUrl, type Toast, toast as toasts } from "@/ipc";
import { useToastShown } from "@/stores/page";
import { cn } from "@/utils/cn";

// Our own icons, by the toast's name. Any other has Chromium's.
const icons: Record<string, Icon> = {
  UrlCopied: Link,
  TabDuplicated: CopyPlus,
  LinkCopied: Link,
  LinkToHighlightCopied: Link,
  ImageCopied: Image,
  AddedToReadingList: Glasses,
  UpToDate: CircleCheck,
  UpdateCheckFailed: CircleAlert
};

/**
 * It is placed from the nearest positioned box, which a window keeps below
 * its caption buttons, where they are at the top right (Windows).
 * `belowBar`: the page there has its address bar atop it, which the toast
 * would cover.
 */
export function BrowserToast({ belowBar = false }: { belowBar?: boolean }) {
  const toast = useToastShown();
  return (
    <ToastView
      // The page's top right, as far in from the top as from the right; below
      // the bar, as far in from it.
      className={cn(
        "absolute right-4.5 z-30",
        belowBar ? "top-[calc(var(--spacing-page-bar)+--spacing(4.5))]" : "top-4.5"
      )}
      toast={
        toast && {
          // Another toast comes in afresh. The same one asked for again
          // (⇧⌘C twice) stays, and jumps.
          key: toast.name,
          request: toast.id,
          text: toast.text,
          icon: toastIcon(toast),
          action: toast.button ? { label: toast.button, onPress: () => toasts.press(toast.id) } : undefined,
          onClose: () => toasts.close(toast.id)
        }
      }
    />
  );
}

// The app's toasts that show their text alone.
const bare = new Set(["Zoom"]);

function toastIcon(toast: Toast): ReactNode {
  if (bare.has(toast.name)) return null;
  if (toast.busy) return <Glyph icon={LoaderCircle} size={16} weight="medium" className="animate-spin" />;
  const Own = icons[toast.name];
  if (Own) return <Glyph icon={Own} size={16} weight="medium" />;
  if (!toast.icon) return null;
  // Chromium's, drawn in its own colour for the window's appearance, which
  // may not be the toast's: its shape in the toast's text colour instead.
  return (
    <span
      style={{ maskImage: `url(${iconUrl(toast.icon)})`, maskSize: "contain", maskRepeat: "no-repeat" }}
      className="size-4 bg-current"
    />
  );
}
