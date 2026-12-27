// The overlay, a zone of the browser's window (browser-window.tsx): what comes
// over the whole window for a while, and takes no room in it. The toasts, the
// dialogs, the tab switcher, the omnibox, and the light as Wren has updated.

import { motion, type MotionValue, useTransform } from "motion/react";
import { Omnibox } from "@/components/omnibox/omnibox";
import type { OmniboxState } from "@/components/omnibox/shown";
import { TabSwitcher } from "@/components/tab-switcher/tab-switcher";
import { ProfileMoveDialog } from "@/components/window/profile-move-dialog";
import { QuitDialog } from "@/components/window/quit-dialog";
import { RecoveryNoticeToast } from "@/components/window/recovery-notice";
import { BrowserToast } from "@/components/window/toast";
import { Updated } from "@/components/window/updated";
import { useAddressBar } from "@/state/address-bar";
import { useTabShape } from "@/state/browser";
import { pageInset, useWindowMargins } from "@/state/margins";
import { useButtonPlaces } from "@/state/window-buttons";

export function Overlay({
  pageTop,
  omnibox
}: {
  /** How far down the window the page starts. */
  pageTop: MotionValue<number>;
  omnibox: OmniboxState;
}) {
  const inset = pageInset(useWindowMargins());
  const { active, fullScreen } = useTabShape();
  // The page at the window's top right has its address bar atop it, which
  // the toast keeps below, or the window's buttons alone, with no tab.
  const buttonsInPage = useButtonPlaces().windows === "page";
  const pageBar = useAddressBar() === "top" && (active !== null || buttonsInPage) && fullScreen === null;
  // As far in from the page's top as from its right.
  const toastTop = useTransform(() => pageTop.get() - inset);
  return (
    // With no height, so that it covers nothing itself. Nor may it have a
    // transform, as what is in it is placed from the window (`fixed`).
    <div id="overlay" className="absolute inset-x-0 top-0">
      <motion.div className="absolute inset-x-0" style={{ top: toastTop }}>
        <BrowserToast belowBar={pageBar} />
      </motion.div>
      <RecoveryNoticeToast />
      <QuitDialog />
      <ProfileMoveDialog />
      <TabSwitcher />
      {omnibox.shown && (
        <Omnibox
          key={omnibox.shown.key}
          target={omnibox.shown.target}
          place={omnibox.shown.place}
          onDone={omnibox.done}
        />
      )}
      {/* Over all else, the window's own. */}
      <Updated />
    </div>
  );
}
