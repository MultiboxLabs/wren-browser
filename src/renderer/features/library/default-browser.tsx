// The card under the Library's list, on every section, that offers to make
// Wren the default browser: Wren's tile, what that does, and Make Default
// under them. It shows only while Wren isn't the default and the user may
// make it so, not where policy chooses. It folds away once Wren is the
// default, and for good once its cross puts it away (the app's
// `defaultBrowserCardDismissed`).

import { X } from "lucide-react";
import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { WrenTile } from "@/components/icons/tile-icon";
import { Button } from "@/components/ui/button/button";
import { useDefaultBrowser, useSettings } from "@/stores/settings";
import { strings } from "@/strings";

/**
 * The card, once macOS has said Wren isn't the default and may be made so,
 * and the settings say it wasn't put away, so it never flashes up before
 * either.
 */
export function DefaultBrowserCard() {
  const reduced = useReducedMotion();
  const settings = useSettings();
  const { state, set } = useDefaultBrowser();
  const shown =
    state?.isDefault === false && state.canSet && settings.read && !settings.values.defaultBrowserCardDismissed;
  return (
    <AnimatePresence initial={false}>
      {shown && (
        <motion.div
          key="card"
          className="shrink-0 overflow-hidden"
          initial={reduced ? { opacity: 0 } : { height: 0, opacity: 0 }}
          animate={{ height: "auto", opacity: 1 }}
          exit={reduced ? { opacity: 0 } : { height: 0, opacity: 0 }}
          transition={{ type: "spring", duration: 0.35, bounce: 0 }}
        >
          {/* Padding, not a margin, so it folds away with the card. */}
          <div className="pt-2">
            <Card onSet={set} onDismiss={() => settings.update({ defaultBrowserCardDismissed: true })} />
          </div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}

function Card({ onSet, onDismiss }: { onSet: () => void; onDismiss: () => void }) {
  return (
    <div className="relative flex flex-col gap-3 rounded-surface bg-fill p-3 shadow-[inset_0_0.5px_0_rgb(255_255_255/0.12)]">
      <div className="flex items-center gap-2.5">
        <WrenTile size={32} />
        <span className="flex min-w-0 flex-1 flex-col gap-0.5">
          {/* Clear of the cross in the corner; the line under it runs on past. */}
          <span className="pr-6 font-medium text-balance">{strings.library.defaultBrowser.make}</span>
          <span className="text-subtitle text-pretty text-fg-2">{strings.library.defaultBrowser.about}</span>
        </span>
      </div>
      {/* Level with the title, close to the corner. */}
      <Button
        shape="none"
        icon={X}
        iconSize={13}
        label={strings.common.buttons.close}
        className="no-drag absolute top-2 right-1.5 grid size-6.5 place-items-center rounded-full"
        onClick={onDismiss}
      />
      <Button variant="bright" className="h-7 w-full rounded-full font-medium" onClick={onSet}>
        {strings.settings.defaultBrowser.makeDefault}
      </Button>
    </div>
  );
}
