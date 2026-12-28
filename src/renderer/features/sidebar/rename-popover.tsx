// A name edited in a popover hanging off what it names, for what has no room
// to edit it in place: a favourite, and a space of the switcher. Return, a
// click elsewhere or a switch to another app keeps the name, and Escape leaves
// it as it was.

import { type ReactNode, useRef } from "react";
import { Popover } from "@/components/ui/popover/popover";
import { TextField } from "@/components/ui/text-field";

export function RenamePopover({
  open,
  name,
  onRename,
  label,
  fieldLabel,
  anchor
}: {
  open: boolean;
  /** The name as it is, which the field starts with. */
  name: string;
  /** The editing is over: the new name, or null if it is as it was. */
  onRename: (name: string | null) => void;
  /** What the popover is, for assistive technology, and its field. */
  label: string;
  fieldLabel: string;
  /** What it hangs off; it must take a ref (a DOM element). */
  anchor: ReactNode;
}) {
  // The name as it is edited, once it is: a click elsewhere, which closes
  // the popover, keeps it, and Escape leaves it.
  const draft = useRef<string | null>(null);
  const finish = () => {
    const edited = draft.current;
    draft.current = null;
    onRename(edited === name ? null : edited);
  };
  return (
    <Popover
      open={open}
      onOpenChange={(open) => !open && finish()}
      onEscape={() => (draft.current = null)}
      label={label}
      anchor={anchor}
    >
      {open && (
        <form
          className="p-2.5"
          onSubmit={(event) => {
            event.preventDefault();
            finish();
          }}
        >
          <TextField
            autoFocus
            defaultValue={name}
            aria-label={fieldLabel}
            onChange={(event) => (draft.current = event.currentTarget.value)}
            onFocus={(event) => event.currentTarget.select()}
            className="w-52"
          />
        </form>
      )}
    </Popover>
  );
}
