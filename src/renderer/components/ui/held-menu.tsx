// The menu of a button that does something of its own when clicked, as Back
// does: a right-click opens it, or the button held down, or dragged down from,
// and it hangs below the button. A press held through can end on an item, which
// chooses it, as in a native menu. It looks as a popover does (popover.tsx),
// its arrow at the button, with rows of its own (held-menu.css).

import { AnimatePresence } from "motion/react";
import { DropdownMenu, Slot } from "radix-ui";
import {
  type KeyboardEvent,
  type MouseEvent,
  type PointerEvent,
  type ReactElement,
  type ReactNode,
  useEffect,
  useRef,
  useState
} from "react";
import { logFailure } from "@/utils/log";
import { useHoldWhile } from "./hold";
import { PopoverBox, popoverOffset } from "./popover";

export type HeldMenuItem = {
  id: string;
  label: string;
  /** Its icon, drawn as it is. */
  mark: ReactNode;
  /** What the pointer resting on it says beside its label, which may be cut short. */
  detail?: string;
};

/** The key or the pointer's press that chose an item, with the modifiers held. */
export type Choice = KeyboardEvent | PointerEvent;

// How long the button is held before the menu opens: past a slow click, and
// short of a wait.
const HOLD = 350;

export function HeldMenu({
  label,
  load,
  onSelect,
  children
}: {
  /** What the menu lists, for assistive technology. */
  label: string;
  /** Reads the items as the menu opens. With none, it doesn't. */
  load: () => Promise<HeldMenuItem[]>;
  /** An item is chosen, with a click of the middle button too. */
  onSelect: (id: string, choice: Choice) => void;
  /** The button, which must take its events and a ref. */
  children: ReactElement;
}) {
  const [open, setOpen] = useState(false);
  const [items, setItems] = useState<HeldMenuItem[]>([]);
  useHoldWhile(open);
  const button = useRef<HTMLButtonElement>(null);
  // The timer of a press under way that may yet open the menu.
  const holding = useRef<number | undefined>(undefined);
  // The press under way opened the menu or closed it, so it is no click.
  const spent = useRef(false);
  // A press or the focus elsewhere closed the menu, and keeps the focus.
  const leftFor = useRef(false);
  // A click made for a press that ends on an item holds no modifiers, so they
  // are read from what made it.
  const choice = useRef<Choice | null>(null);

  const letGo = () => {
    clearTimeout(holding.current);
    holding.current = undefined;
  };
  useEffect(() => () => clearTimeout(holding.current), []);

  const show = () => {
    letGo();
    spent.current = true;
    load().then((items) => {
      if (items.length === 0) return;
      leftFor.current = false;
      setItems(items);
      setOpen(true);
    }, logFailure);
  };
  const usable = (event: { currentTarget: Element }) => !event.currentTarget.matches(":disabled");

  return (
    <DropdownMenu.Root modal={false} open={open} onOpenChange={setOpen}>
      <span className="relative flex shrink-0">
        <Slot.Root
          ref={button}
          aria-haspopup="menu"
          aria-expanded={open}
          data-state={open ? "open" : "closed"}
          onPointerDown={(event: PointerEvent) => {
            // Pressed while the menu is open, it only closes it.
            spent.current = open;
            if (open || !usable(event) || event.button !== 0 || event.ctrlKey) return;
            letGo();
            holding.current = window.setTimeout(show, HOLD);
          }}
          onPointerUp={letGo}
          onPointerCancel={letGo}
          onPointerLeave={(event: PointerEvent) => {
            if (holding.current === undefined) return;
            letGo();
            if (event.clientY >= event.currentTarget.getBoundingClientRect().bottom) show();
          }}
          onKeyDown={() => (spent.current = false)}
          onClickCapture={(event: MouseEvent) => {
            if (!spent.current) return;
            spent.current = false;
            event.preventDefault();
            event.stopPropagation();
          }}
          onContextMenu={(event: MouseEvent) => {
            if (!usable(event)) return;
            event.preventDefault();
            event.stopPropagation();
            if (!spent.current) show();
          }}
        >
          {children}
        </Slot.Root>
        {/* What the menu hangs off, in the trigger's place: Radix's own opens on
            a click, which is the button's. */}
        <DropdownMenu.Trigger asChild>
          <span aria-hidden className="pointer-events-none absolute inset-0" />
        </DropdownMenu.Trigger>
      </span>
      <AnimatePresence>
        {open && (
          <DropdownMenu.Portal key="held-menu" forceMount>
            <DropdownMenu.Content
              asChild
              forceMount
              aria-label={label}
              aria-labelledby={undefined}
              sideOffset={popoverOffset(true)}
              collisionPadding={8}
              // A right-click in it is not one on what it is opened from, such
              // as the window's title bar, whose menu would open over it.
              onContextMenu={(event) => {
                event.preventDefault();
                event.stopPropagation();
              }}
              onInteractOutside={() => (leftFor.current = true)}
              onCloseAutoFocus={() => {
                if (!leftFor.current) button.current?.focus({ preventScroll: true });
              }}
            >
              {/* Smaller corners than a popover's: with a row or two, those would
                  round it into a pill. */}
              <PopoverBox arrow={DropdownMenu.Arrow} className="[--surface-radius:var(--radius-surface)]">
                <div className="ui-held-menu overflow-y-auto overscroll-contain text-menu-item scrollbar-none">
                  {items.map(({ id, label, mark, detail }) => (
                    <DropdownMenu.Item
                      key={id}
                      textValue={label}
                      title={detail}
                      onKeyDown={(event) => (choice.current = event)}
                      onPointerUp={(event) => {
                        choice.current = event;
                        if (event.button !== 1) return;
                        // No click comes of the middle button.
                        event.preventDefault();
                        onSelect(id, event);
                        setOpen(false);
                      }}
                      onSelect={() => {
                        if (choice.current) onSelect(id, choice.current);
                      }}
                      className="ui-held-menu-item"
                    >
                      {mark}
                      <span className="min-w-0 truncate">{label}</span>
                    </DropdownMenu.Item>
                  ))}
                </div>
              </PopoverBox>
            </DropdownMenu.Content>
          </DropdownMenu.Portal>
        )}
      </AnimatePresence>
    </DropdownMenu.Root>
  );
}
