// The buttons under the theme picker's controls that leave the theme or keep
// it, for a picker that previews what it edits elsewhere. They are drawn on
// the theme, as the controls are, in the picker's colours (palette.ts): Cancel
// a faint fill, and Save solid, as the knob of a slider is.

import { motion } from "motion/react";
import { press } from "@/components/ui/press";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";

// Their corners follow the popover's, which they are in by their margin (p-2),
// and are never square, as they would be in the small ones of Windows'.
const BUTTON = cn(
  "h-8 flex-1 rounded-[max(calc(var(--radius-surface-large)-8px),4px)] font-medium outline-none",
  "transition-[background-color,color] duration-100 ease-out",
  "focus-visible:ring-2 focus-visible:ring-(--picker-foreground)"
);

export function PickerAnswers({
  changed,
  saving,
  failed,
  onCancel,
  onSave
}: {
  /** The theme is another than it was, so there is one to save. */
  changed: boolean;
  /** Being saved: neither can be pressed. */
  saving: boolean;
  /** It could not be saved, which is said over the buttons. */
  failed: boolean;
  onCancel: () => void;
  onSave: () => void;
}) {
  return (
    <div className="flex shrink-0 flex-col gap-2 p-2">
      {failed && (
        <p role="alert" className="text-center text-subtitle">
          {strings.library.editSpace.failed}
        </p>
      )}
      <div className="flex gap-2">
        <motion.button
          {...press(0.97)}
          type="button"
          disabled={saving}
          onClick={onCancel}
          className={cn(BUTTON, "bg-(--picker-panel) enabled:hover:bg-(--picker-hover)")}
        >
          {strings.common.buttons.cancel}
        </motion.button>
        <motion.button
          {...press(0.97)}
          type="button"
          disabled={!changed || saving}
          onClick={onSave}
          className={cn(
            BUTTON,
            "enabled:bg-(--picker-solid) enabled:text-(--picker-on-solid)",
            "disabled:bg-(--picker-panel) disabled:text-(--picker-glyph)"
          )}
        >
          {strings.common.buttons.save}
        </motion.button>
      </div>
    </div>
  );
}
