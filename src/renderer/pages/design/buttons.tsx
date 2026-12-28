// The buttons wren://design shows: every variant, on what it stands on where
// Wren uses it, and every shape.

import { Bookmark, Plus, Search, Settings } from "lucide-react";
import type { ReactNode } from "react";
import { Button, type ButtonShape, type ButtonVariant } from "@/components/ui/button/button";
import { ButtonGroup, ButtonGroupSeparator } from "@/components/ui/button/button-group";
import { cn } from "@/utils/cn";
import { Named, Spec } from "./spec";

// What a variant stands on where Wren uses it.
type Ground = "window" | "surface" | "page";

// Every variant, with what it is for: one left out fails to type check.
const VARIANTS: Record<ButtonVariant, { use: string; ground: Ground }> = {
  plain: { use: "In a toolbar", ground: "window" },
  filled: { use: "In a grid", ground: "window" },
  bare: { use: "A small action set in a line", ground: "window" },
  bright: { use: "What a card on the window asks", ground: "window" },
  solid: { use: "The one thing a page in a tab asks", ground: "window" },
  raised: { use: "On a popover or a dialog", ground: "surface" },
  prominent: { use: "A dialog’s default", ground: "surface" },
  overlay: { use: "Over a darkened page", ground: "page" }
};

const COLUMNS = "grid w-full max-w-125 grid-cols-4 items-center justify-items-start gap-x-4 px-4";

// Every shape but `none`, which is laid out by what uses it.
const SHAPES: Record<Exclude<ButtonShape, "none">, ReactNode> = {
  square: <Button variant="filled" shape="square" icon={Plus} label="New Tab" />,
  small: <Button variant="filled" shape="small" icon={Plus} iconSize={14} label="New Tab" />,
  text: (
    <Button variant="filled" shape="text">
      Button
    </Button>
  ),
  large: (
    <Button variant="filled" shape="large">
      Cancel
    </Button>
  ),
  inline: (
    <Button variant="bare" shape="inline">
      Manage
    </Button>
  ),
  row: (
    <Button variant="filled" shape="row" icon={Settings} className="h-9 w-40">
      Settings
    </Button>
  ),
  tile: <Button variant="filled" shape="tile" icon={Settings} label="Settings" className="size-11" />
};

export function Buttons() {
  return (
    <>
      <Spec name="Variant">
        <div className={cn(COLUMNS, "text-caption text-fg-3")}>
          <span>Text</span>
          <span>Icon</span>
          <span>On</span>
          <span>Disabled</span>
        </div>
      </Spec>
      {(Object.keys(VARIANTS) as ButtonVariant[]).map((variant) => {
        const { use, ground } = VARIANTS[variant];
        return (
          <Spec key={variant} name={variant} use={use}>
            <div
              data-scheme={ground === "surface" ? "system" : undefined}
              className={cn(
                COLUMNS,
                ground === "surface" && "surface py-4",
                ground === "page" && "rounded-surface bg-black/55 py-4"
              )}
            >
              <Button variant={variant}>Button</Button>
              <Button variant={variant} icon={Plus} label="New Tab" />
              <Button variant={variant} icon={Bookmark} label="Bookmark" pressed />
              <Button variant={variant} disabled>
                Button
              </Button>
            </div>
          </Spec>
        );
      })}
      <Spec name="Shape" use="Its size and corners." className="items-end">
        {Object.entries(SHAPES).map(([shape, sample]) => (
          <Named key={shape} name={shape}>
            <span className="flex">{sample}</span>
          </Named>
        ))}
      </Spec>
      <Spec name="ButtonGroup" use="Buttons that share one glass.">
        <ButtonGroup>
          <Button icon={Plus} label="New Tab" />
          <ButtonGroupSeparator />
          <Button icon={Search} label="Search" />
        </ButtonGroup>
      </Spec>
    </>
  );
}
