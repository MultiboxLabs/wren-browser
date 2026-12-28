// The Library's rail: its sections, and at its foot, Back and Settings.

import { Settings } from "lucide-react";
import { motion, type MotionValue, useTransform } from "motion/react";
import { BackIcon } from "@/components/icons/icons";
import { Button } from "@/components/ui/button/button";
import { Glyph } from "@/components/ui/glyph";
import { FOOTER_BUTTON } from "@/features/sidebar/footer-button";
import { hasApp, settings } from "@/ipc";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { logFailure } from "@/utils/log";
import { hasNativeWindowButtons } from "@/utils/platform";
import { type LibraryMotion, RAIL_PANEL, railShift } from "./motion";
import { type Section, sections } from "./sections";

/**
 * A panel of its own from the window's edge, past the sidebar's left
 * padding, a little lighter than the window. `motion` slides it in and out,
 * and `overhang` is how far above the sidebar its floating panel shows.
 */
export function LibraryRail({
  section,
  onChoose,
  onClose,
  motion: steps,
  overhang
}: {
  section: Section;
  onChoose: (section: Section) => void;
  onClose: () => void;
  motion: LibraryMotion;
  overhang: MotionValue<number>;
}) {
  const x = useTransform(() => railShift(steps));
  const top = useTransform(() => -overhang.get());
  // Out past the window's edge, it is hidden: its panel's edge would show.
  const visibility = useTransform(() => (steps.rail.get() === 0 ? "hidden" : "visible"));
  return (
    <motion.nav
      aria-label={strings.library.panel.label}
      // Up to the panel's top, with its buttons left where they are.
      style={{ x, visibility, width: RAIL_PANEL, top, paddingTop: overhang }}
      className="absolute inset-y-0 -left-2 flex flex-col bg-fill/45"
    >
      {/* Room for movable native window buttons on macOS. */}
      {hasNativeWindowButtons() && <div className="h-11 shrink-0" />}
      <div className="flex flex-1 flex-col justify-center gap-2.5 px-1.5">
        {sections.map(({ id, name, icon: Icon }) => (
          <Button
            key={id}
            shape="none"
            pressed={id === section}
            aria-current={id === section ? "page" : undefined}
            onPointerDown={(event) => event.button === 0 && onChoose(id)}
            className="flex h-16.5 flex-col items-center justify-center gap-1.5 rounded-field"
          >
            <span className={id === section ? "glyph-1" : "glyph-2"}>
              <Glyph icon={Icon} size={22} weight="light" />
            </span>
            <span className={cn("text-caption font-semibold", id === section ? "text-fg" : "text-fg-2")}>{name}</span>
          </Button>
        ))}
      </div>
      {/* Back where the sidebar's Library button was, so it is still
          under the pointer, and Settings across from it. */}
      <div className="flex h-12.5 shrink-0 items-center justify-between px-2">
        <Button
          variant="quiet"
          icon={BackIcon}
          label={strings.library.panel.close}
          className={FOOTER_BUTTON}
          onClick={onClose}
        />
        <Button
          variant="quiet"
          icon={Settings}
          label={strings.library.panel.settings}
          className={FOOTER_BUTTON}
          onClick={() => {
            if (hasApp) settings.showWindow().catch(logFailure);
          }}
        />
      </div>
    </motion.nav>
  );
}
