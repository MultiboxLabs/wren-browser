// A pull-down menu, as a native one: it opens on press, an item may be
// checked, commands come after the items, below a separator, and it is light
// or dark as the system is, not the space. One menu for every platform, drawn
// as each platform draws its own (menu.css): on macOS, compact rows with a
// column of checks; on Windows, a flyout whose checked item has the accent's
// bar at its start instead.

import { DropdownMenu } from "radix-ui";
import { type ReactNode, useState } from "react";
import { Glyph, type Icon } from "@/components/ui/glyph";
import { useHoldWhile } from "@/hooks/hold";

export type MenuItem<Id extends string> = {
  id: Id;
  label: string;
  /** Its icon, of Lucide's; or `mark`, drawn as it is, as a space's own. */
  icon?: Icon;
  mark?: ReactNode;
};

/** What the menu does, rather than chooses: "New Profile…" under the profiles. */
export type MenuCommand = { label: string; onSelect: () => void };

export function Menu<Id extends string>({
  trigger,
  disabled,
  items,
  checked,
  onSelect,
  commands = [],
  align = "start"
}: {
  /** Opens the menu; it must take a ref (a DOM element). */
  trigger: ReactNode;
  /** Disables the trigger too. Set on the trigger alone, a press would still open the menu. */
  disabled?: boolean;
  items: MenuItem<Id>[];
  /** The item checked; none leaves out the column of checks, for a menu that chooses nothing that stays. */
  checked?: Id;
  onSelect: (id: Id) => void;
  commands?: MenuCommand[];
  /** Which edge of the trigger it lines up with: its start, or its end, for a trigger at the window's end. */
  align?: "start" | "end";
}) {
  const [open, setOpen] = useState(false);
  useHoldWhile(open);
  // A menu that checks nothing, one of places to go, has no column for it.
  const checks = checked !== undefined;
  return (
    <DropdownMenu.Root modal={false} onOpenChange={setOpen}>
      <DropdownMenu.Trigger asChild disabled={disabled}>
        {trigger}
      </DropdownMenu.Trigger>
      <DropdownMenu.Portal>
        <DropdownMenu.Content
          align={align}
          sideOffset={4}
          collisionPadding={6}
          data-scheme="system"
          // A menu that chooses, which Windows draws with taller rows.
          data-checks={checks || undefined}
          // A right-click in it is not one on what it is opened from, such as the
          // window's title bar, whose menu would open over it.
          onContextMenu={(event) => {
            event.preventDefault();
            event.stopPropagation();
          }}
          // Over the window's title bar or sidebar too: a press on an item is
          // the item's, not a drag of the window.
          className="surface surface-small surface-over-page ui-menu no-drag z-50 min-w-45 text-menu-item"
        >
          {items.map(({ id, label, icon: Icon, mark }) => (
            <DropdownMenu.Item
              key={id}
              role={checks ? "menuitemradio" : "menuitem"}
              aria-checked={checks ? id === checked : undefined}
              textValue={label}
              onSelect={() => onSelect(id)}
              className="ui-menu-item"
            >
              {checks && (
                <span aria-hidden className="ui-menu-check">
                  {id === checked ? "✓" : ""}
                </span>
              )}
              {Icon ? <Glyph icon={Icon} size={14} /> : mark}
              {label}
            </DropdownMenu.Item>
          ))}
          {commands.length > 0 && <DropdownMenu.Separator className="ui-menu-separator" />}
          {commands.map(({ label, onSelect }) => (
            <DropdownMenu.Item key={label} onSelect={onSelect} className="ui-menu-item">
              {checks && <span className="ui-menu-check" />}
              {label}
            </DropdownMenu.Item>
          ))}
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  );
}
