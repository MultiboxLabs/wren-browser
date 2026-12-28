// What wren://design shows over the window, each from the button that opens it.
// They are light or dark as the system is, not as the page's theme.

import { Link } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/button/button";
import { Dialog } from "@/components/ui/dialog/dialog";
import { Glyph } from "@/components/ui/glyph";
import { HoverCard } from "@/components/ui/hover-card";
import { Popover } from "@/components/ui/popover/popover";
import { PopoverMenu } from "@/components/ui/popover-menu/popover-menu";
import { SearchField } from "@/components/ui/search-field";
import { Toast, type ToastContent } from "@/components/ui/toast/toast";
import { Tooltip } from "@/components/ui/tooltip/tooltip";
import { Spec } from "./spec";

export function Overlays() {
  const [popover, setPopover] = useState(false);
  const [search, setSearch] = useState("");
  const [card, setCard] = useState(false);
  const [dialog, setDialog] = useState(false);
  const [toast, setToast] = useState<ToastContent | null>(null);
  return (
    <>
      <Spec name="Tooltip" use="Names what has no name in sight. A Button’s label is its own.">
        <Tooltip label="A tooltip">
          <span className="rounded-control bg-fill px-2.5 py-1.5">Rest the pointer here</span>
        </Tooltip>
      </Spec>
      <Spec name="Popover" use="A few controls, beside the button that opened them.">
        <Popover
          open={popover}
          onOpenChange={setPopover}
          label="Popover"
          trigger={<Button variant="filled">Open Popover</Button>}
        >
          <div className="flex w-56 flex-col gap-3 p-4">
            <p>Text and controls, on the one material.</p>
            <SearchField value={search} onChange={setSearch} label="Search Icons" placeholder="Search…" />
          </div>
        </Popover>
      </Spec>
      <Spec name="HoverCard" use="More about what the pointer rests on.">
        <HoverCard
          open={card}
          onOpenChange={setCard}
          label="Hover Card"
          trigger={<Button variant="filled">Rest the Pointer Here</Button>}
        >
          <p className="w-48 p-4">Shown while the pointer rests on it.</p>
        </HoverCard>
      </Spec>
      <Spec name="PopoverMenu" use="A button’s other choices, such as the pages Back goes to.">
        <PopoverMenu
          label="Popover Menu"
          load={() =>
            Promise.resolve([
              { id: "one", label: "First Page", mark: <Glyph icon={Link} size={14} /> },
              { id: "two", label: "Second Page", mark: <Glyph icon={Link} size={14} /> }
            ])
          }
          onSelect={() => {}}
        >
          <Button variant="filled">Press and Hold</Button>
        </PopoverMenu>
      </Spec>
      <Spec name="Dialog" use="Asks something, and waits for the answer.">
        <Button variant="filled" onClick={() => setDialog(true)}>
          Open Dialog
        </Button>
      </Spec>
      <Spec name="Toast" use="Says that something was done.">
        <Button
          variant="filled"
          onClick={() =>
            setToast({
              key: "copied",
              // Another each time, so a toast that shows jumps.
              request: Date.now(),
              text: "Copied current URL",
              icon: <Glyph icon={Link} size={16} />,
              action: { label: "Undo", onPress: () => setToast(null) },
              onClose: () => setToast(null)
            })
          }
        >
          Show Toast
        </Button>
      </Spec>
      <Dialog
        open={dialog}
        onOpenChange={setDialog}
        title="Delete “Work”?"
        description="Its tabs are closed, and can’t be brought back."
        action={{ label: "Delete", onPress: () => {} }}
        keys
      />
      <Toast toast={toast} className="fixed top-4.5 right-4.5 z-30" />
    </>
  );
}
