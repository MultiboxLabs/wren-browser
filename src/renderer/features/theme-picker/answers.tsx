// The buttons under the theme picker's controls that leave the theme or keep
// it, for a picker that previews what it edits elsewhere. They are drawn on
// the theme, as the controls are, in the picker's colours (palette.ts): Cancel
// a faint fill, and Save solid, as the knob of a slider is.

import { Button } from "@/components/ui/button/button";
import { strings } from "@/strings";

// Their corners follow the popover's, which they are in by their margin (p-2),
// and are never square, as they would be in the small ones of Windows'.
const BUTTON = "h-8 flex-1 rounded-[max(calc(var(--radius-surface-large)-8px),4px)] font-medium";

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
        <Button variant="filled" disabled={saving} onClick={onCancel} className={BUTTON}>
          {strings.common.buttons.cancel}
        </Button>
        <Button variant="solid" disabled={!changed || saving} onClick={onSave} className={BUTTON}>
          {strings.common.buttons.save}
        </Button>
      </div>
    </div>
  );
}
