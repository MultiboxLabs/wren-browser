// Whether Wren opens the links clicked in other apps: a settings row
// (components/settings/group.tsx) with Wren's bird on its tile, a line that
// says where things stand, and Make Default at its end. Once Wren is the
// default, the button goes and a tick comes onto the tile. Onboarding's
// step says the same in its own words (`defaultBrowserText`).

import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import type { DefaultBrowser } from "@/ipc";
import { PushButton } from "@/components/settings/controls";
import { Row } from "@/components/settings/group";
import { TileBadge, WrenTile } from "@/components/tile-icon";
import { strings } from "@/strings";

// Its lines, by whether Wren is the default and may be made so.
export function defaultBrowserText({ isDefault, canSet }: DefaultBrowser) {
  if (isDefault)
    return { title: strings.settings.defaultBrowser.isDefault, about: strings.settings.defaultBrowser.isDefaultAbout };
  return {
    title: strings.settings.defaultBrowser.make,
    about: canSet ? strings.settings.defaultBrowser.makeAbout : strings.settings.defaultBrowser.managed
  };
}

export function DefaultBrowserRow({ state, onSet }: { state: DefaultBrowser; onSet: () => void }) {
  const reduced = useReducedMotion();
  const isDefault = state.isDefault === true;
  const { title, about } = defaultBrowserText(state);
  return (
    <Row
      label={title}
      description={about}
      icon={
        <WrenTile size={40}>
          <AnimatePresence initial={false}>
            {isDefault && (
              <motion.span
                key="tick"
                className="absolute -right-1.5 -bottom-1.5"
                initial={reduced ? { opacity: 0 } : { scale: 0.4, opacity: 0 }}
                animate={{ scale: 1, opacity: 1 }}
                exit={{ opacity: 0 }}
                transition={{ type: "spring", duration: 0.4, bounce: 0.35 }}
              >
                <Tick />
              </motion.span>
            )}
          </AnimatePresence>
        </WrenTile>
      }
      control={({ labelId }) =>
        !isDefault && (
          <PushButton disabled={!state.canSet} onClick={onSet} aria-describedby={labelId}>
            {strings.settings.defaultBrowser.makeDefault}
          </PushButton>
        )
      }
    />
  );
}

// A green badge with a white tick.
function Tick() {
  return (
    <TileBadge tone="green">
      <path d="M5.6 9.2 7.8 11.3 12.4 6.7" />
    </TileBadge>
  );
}
