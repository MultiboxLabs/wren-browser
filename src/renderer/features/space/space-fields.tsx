// What a space's editors share, the Library's dialog, the sidebar's form for
// a new one and the space switcher's menu: the popovers that choose its icon
// and its theme, each opened by a control of the editor's own, or by the
// editor itself (`opened`).

import { type ReactNode, useState } from "react";
import { IconPicker } from "@/features/icon-picker/icon-picker";
import { ThemePicker } from "@/features/theme-picker/theme-picker";
import { Popover } from "@/components/ui/popover/popover";
import type { SpaceTheme } from "@/ipc";
import { strings } from "@/strings";

/** Whether a popover is open, for one its editor opens, beside an `anchor`. */
type Opened = { open: boolean; onOpenChange: (open: boolean) => void };

// What says whether a popover is open: its editor, or else its trigger.
function useOpened(opened: Opened | undefined): Opened {
  const [open, onOpenChange] = useState(false);
  return opened ?? { open, onOpenChange };
}

/**
 * The icon picker, below `trigger`, a `Button` (components/ui/button/button.tsx), which keeps
 * still as it opens it. A choice closes it.
 */
export function IconPopover({
  icon,
  onChange,
  trigger,
  anchor,
  opened
}: {
  icon: string;
  onChange: (icon: string) => void;
  trigger?: ReactNode;
  /** What it is placed by, in place of `trigger`. */
  anchor?: ReactNode;
  opened?: Opened;
}) {
  const popover = useOpened(opened);
  const choose = (next: string) => {
    onChange(next);
    popover.onOpenChange(false);
  };
  return (
    <Popover {...popover} label={strings.library.editSpace.icon} trigger={trigger} anchor={anchor}>
      <IconPicker value={icon} onChange={choose} />
    </Popover>
  );
}

/**
 * The theme picker, beside `trigger`, a `Button` (components/ui/button/button.tsx), which keeps
 * still as it opens it. `answers` are the buttons that keep the theme or leave
 * it, under the picker.
 */
export function ThemePopover({
  theme,
  onChange,
  trigger,
  anchor,
  opened,
  answers
}: {
  theme: SpaceTheme;
  onChange: (theme: SpaceTheme) => void;
  trigger?: ReactNode;
  /** What it is placed by, in place of `trigger`. */
  anchor?: ReactNode;
  opened?: Opened;
  answers?: ReactNode;
}) {
  const popover = useOpened(opened);
  return (
    <Popover
      {...popover}
      label={strings.library.editSpace.theme}
      // Beside what it is in: it is taller than there is room for above or below it.
      side="right"
      // The theme swatch fills the card edge to edge, so a neutral arrow would show a seam.
      arrow={false}
      trigger={trigger}
      anchor={anchor}
    >
      <ThemePicker
        value={theme}
        onChange={onChange}
        answers={answers}
        className="max-h-(--radix-popover-content-available-height) rounded-surface-large"
      />
    </Popover>
  );
}
