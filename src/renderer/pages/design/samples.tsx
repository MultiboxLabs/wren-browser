// What wren://design shows of Wren's look (design.tsx has the page): each
// of the shared controls (components/ui) in each of its kinds, the icons at
// each weight (ui/glyph.tsx), then the theme's names (theme-names.ts). They
// are drawn on the window, so they take its scheme and its space's colour as
// the page's theme changes.

import { Bookmark, Check, File, Link, Music, Plus, RotateCw, Search, Settings, Star } from "lucide-react";
import { Fragment, type ReactNode, useLayoutEffect, useRef, useState } from "react";
import { Button, type ButtonShape, type ButtonVariant } from "@/components/ui/button/button";
import { ButtonGroup, ButtonGroupSeparator } from "@/components/ui/button/button-group";
import { Checkbox } from "@/components/ui/checkbox";
import { Dialog } from "@/components/ui/dialog/dialog";
import { Glyph, type GlyphWeight } from "@/components/ui/glyph";
import { HoverCard } from "@/components/ui/hover-card";
import { Keycap } from "@/components/ui/keycap";
import { ListRow } from "@/components/ui/list-row";
import { Loading } from "@/components/ui/loading";
import { Menu } from "@/components/ui/menu/menu";
import { Popover } from "@/components/ui/popover/popover";
import { PopoverMenu } from "@/components/ui/popover-menu/popover-menu";
import { Notes } from "@/features/media/notes";
import { SearchField } from "@/components/ui/search-field";
import { Segmented } from "@/components/ui/segmented";
import { Slider } from "@/components/ui/slider/slider";
import { Switch } from "@/components/ui/switch/switch";
import { TextField } from "@/components/ui/text-field";
import { Toast, type ToastContent } from "@/components/ui/toast/toast";
import { Tooltip } from "@/components/ui/tooltip/tooltip";
import { cn } from "@/utils/cn";
import { COLOURS, CORNERS, DURATIONS, nameOf, SHADOWS, TYPE } from "./theme-names";

// Every variant, with what it is for: one left out fails to type check.
const VARIANTS: Record<ButtonVariant, string> = {
  plain: "A toolbar",
  quiet: "A row of large buttons",
  filled: "A grid",
  raised: "On a popover",
  prominent: "A dialog’s default",
  bright: "A card on the window",
  solid: "A page in a tab",
  overlay: "Over a page",
  bare: "Set in a line"
};

// Every shape but `none`, which is laid out by what uses it.
const SHAPES: Record<Exclude<ButtonShape, "none">, ReactNode> = {
  square: <Button variant="raised" shape="square" icon={Plus} label="New Tab" />,
  small: <Button variant="raised" shape="small" icon={Plus} iconSize={14} label="New Tab" />,
  text: (
    <Button variant="raised" shape="text">
      Button
    </Button>
  ),
  large: (
    <Button variant="raised" shape="large">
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

// Icons of a few shapes, a line, a curve, a closed outline, at each weight
// and at the sizes Wren draws them most.
const GLYPH_WEIGHTS: GlyphWeight[] = ["light", "regular", "medium", "bold"];
const GLYPH_SIZES = [12, 14, 17, 22];
const GLYPHS = [Plus, Check, Search, Star];

type Sort = "name" | "date" | "size";

const SORTS: { id: Sort; label: string }[] = [
  { id: "name", label: "Name" },
  { id: "date", label: "Date Added" },
  { id: "size", label: "Size" }
];

export function Samples() {
  return (
    <>
      <Buttons />
      <Controls />
      <Rows />
      <Surfaces />
      <Icons />
      <Section title="Colours">
        <div className="grid grid-cols-[repeat(auto-fill,minmax(96px,1fr))] gap-3">
          {COLOURS.map((className) => (
            <Labelled key={className} name={nameOf(className)}>
              <span className={cn("block h-10 w-full rounded-control", className)} />
            </Labelled>
          ))}
          {/* The space's colour, as what is drawn of it alone shows it. */}
          <Labelled name="space-shown">
            <span className="block h-10 w-full rounded-control bg-(--space-shown)" />
          </Labelled>
        </div>
      </Section>
      <Section title="Type">
        <div className="flex flex-col gap-3">
          {TYPE.map((className) => (
            <TypeSample key={className} className={className} />
          ))}
        </div>
      </Section>
      <Section title="Corners">
        <div className="grid grid-cols-[repeat(auto-fill,minmax(64px,1fr))] gap-3">
          {CORNERS.map((className) => (
            <Labelled key={className} name={nameOf(className)}>
              <span className={cn("block size-14 bg-fill", className)} />
            </Labelled>
          ))}
        </div>
      </Section>
      <Section title="Durations">
        {/* Under the pointer, all four fill together. */}
        <div className="group flex flex-col gap-3">
          {DURATIONS.map((className) => (
            <Labelled key={className} name={nameOf(className)}>
              <span className="block h-2 w-50 overflow-hidden rounded-full bg-fill">
                <span
                  className={cn(
                    "block size-full origin-left scale-x-10 rounded-full bg-accent transition-[scale] ease-out-strong group-hover:scale-x-100",
                    className
                  )}
                />
              </span>
            </Labelled>
          ))}
        </div>
      </Section>
      <Section title="Shadows">
        <div className="flex flex-wrap gap-6">
          {SHADOWS.map((className) => (
            <Labelled key={className} name={nameOf(className)}>
              <span className={cn("block size-14 rounded-control bg-raised", className)} />
            </Labelled>
          ))}
        </div>
      </Section>
    </>
  );
}

function Buttons() {
  return (
    <Section title="Buttons">
      <div className="grid grid-cols-[repeat(auto-fill,minmax(150px,1fr))] gap-x-4 gap-y-5">
        {(Object.keys(VARIANTS) as ButtonVariant[]).map((variant) => (
          <Labelled key={variant} name={variant} use={VARIANTS[variant]}>
            <div className="flex items-center gap-1.5">
              <Button variant={variant}>Button</Button>
              <Button variant={variant} icon={Plus} label="New Tab" />
              <Button variant={variant} disabled>
                Off
              </Button>
            </div>
          </Labelled>
        ))}
      </div>
      <div className="flex flex-wrap items-end gap-6">
        {Object.entries(SHAPES).map(([shape, sample]) => (
          <Labelled key={shape} name={shape}>
            {sample}
          </Labelled>
        ))}
        <Labelled name="pressed">
          <Button icon={Bookmark} label="Bookmark" pressed />
        </Labelled>
        <Labelled name="group">
          <ButtonGroup>
            <Button icon={Plus} label="New Tab" />
            <ButtonGroupSeparator />
            <Button icon={Search} label="Search" />
          </ButtonGroup>
        </Labelled>
      </div>
    </Section>
  );
}

function Controls() {
  const [offset, setOffset] = useState(4);
  const [on, setOn] = useState(true);
  const [checked, setChecked] = useState(false);
  const [playing, setPlaying] = useState(false);
  const [sort, setSort] = useState<Sort>("name");
  const [search, setSearch] = useState("Work");
  return (
    <Section title="Controls">
      <div className="flex flex-wrap items-center gap-6">
        <label className="flex items-center gap-2">
          <Switch checked={on} onCheckedChange={setOn} />
          Block Ads
        </label>
        <Switch label="Disabled" checked={false} onCheckedChange={() => {}} disabled />
        <div className="w-50">
          <Slider
            label="Offset"
            value={offset}
            min={-16}
            max={16}
            ticks={[{ value: -16, label: "Less" }, { value: 0 }, { value: 16, label: "More" }]}
            valueText={String}
            onChange={setOffset}
          />
        </div>
        <Checkbox checked={checked} onCheckedChange={setChecked}>
          Show Bookmarks
        </Checkbox>
        <Button
          variant="raised"
          icon={
            <Notes playing={playing}>
              <Glyph icon={Music} size={16} />
            </Notes>
          }
          pressed={playing}
          onClick={() => setPlaying(!playing)}
        >
          Play
        </Button>
        <Menu
          trigger={<Button variant="raised">Sort by {SORTS.find(({ id }) => id === sort)?.label}</Button>}
          items={SORTS}
          checked={sort}
          onSelect={setSort}
          commands={[{ label: "Reset", onSelect: () => setSort("name") }]}
        />
      </div>
      <div className="flex flex-wrap gap-3">
        <SearchField value={search} onChange={setSearch} label="Search" placeholder="Search…" className="w-64" />
        <TextField placeholder="Name" className="w-48" />
        <TextField defaultValue="Personal" className="w-48" />
        <TextField placeholder="Disabled" disabled className="w-40" />
      </div>
      <div className="flex flex-wrap items-center gap-6">
        <Segmented
          label="Sort"
          options={SORTS.map(({ id, label }) => ({ value: id, label }))}
          value={sort}
          onChange={setSort}
        />
        <span className="flex items-center gap-1.5">
          Open <Keycap>⌘O</Keycap>
        </span>
        <span className="-mt-10">
          <Loading />
        </span>
      </div>
    </Section>
  );
}

// Rows as the Library lists them: its profiles, and downloads, of which one
// failed and one's file is gone. A press selects one, as there.
const PROFILES = [
  { name: "Personal", spaces: "3 spaces", colour: "oklch(0.62 0.19 295)" },
  { name: "Work", spaces: "2 spaces", colour: "oklch(0.62 0.15 245)" },
  { name: "Side Project", spaces: "1 space", colour: "oklch(0.66 0.15 45)" }
];
const DOWNLOADS = [
  { name: "Invoice March.pdf", line: "2.4 MB" },
  { name: "Holiday Photos.zip", line: "Failed", failed: true },
  { name: "Old Notes.txt", line: "Deleted", gone: true }
];

function Rows() {
  const [profile, setProfile] = useState("Work");
  const [download, setDownload] = useState("");
  return (
    <Section title="Rows">
      <div className="flex flex-wrap gap-8">
        <div className="flex w-65 flex-col gap-0.5">
          {PROFILES.map(({ name, spaces, colour }) => (
            <ListRow
              key={name}
              selected={name === profile}
              onPointerDown={() => setProfile(name)}
              tile={
                <span
                  className="grid size-9 place-items-center rounded-full font-semibold text-white"
                  style={{ background: colour }}
                >
                  {name[0]}
                </span>
              }
              title={name}
              trailing={<span className="pr-1.5 text-subtitle text-fg-2">{spaces}</span>}
            />
          ))}
        </div>
        <div className="flex w-65 flex-col">
          {DOWNLOADS.map(({ name, line, failed, gone }) => (
            <ListRow
              key={name}
              selected={name === download}
              onPointerDown={() => setDownload(name)}
              tile={
                <span className="grid size-10 place-items-center glyph-2">
                  <Glyph icon={File} size={26} weight="light" />
                </span>
              }
              title={name}
              subtitle={line}
              faint={gone}
              trailing={failed && <Button icon={RotateCw} iconSize={14} label="Try Again" className="size-6" />}
              className="h-13"
            />
          ))}
        </div>
      </div>
    </Section>
  );
}

// What shows over the window, each from the button that opens it. They are
// light or dark as the system is, not as the page's theme.
function Surfaces() {
  const [popover, setPopover] = useState(false);
  const [search, setSearch] = useState("");
  const [card, setCard] = useState(false);
  const [dialog, setDialog] = useState(false);
  const [toast, setToast] = useState<ToastContent | null>(null);
  return (
    <Section title="Over the Window">
      <div className="flex flex-wrap items-center gap-3">
        <Tooltip label="A tooltip">
          <span className="px-2.5">Tooltip</span>
        </Tooltip>
        <Popover
          open={popover}
          onOpenChange={setPopover}
          label="Popover"
          trigger={<Button variant="raised">Popover</Button>}
        >
          <div className="flex w-56 flex-col gap-3 p-4">
            <p>Text and controls, on the one material.</p>
            <SearchField value={search} onChange={setSearch} label="Search Icons" placeholder="Search…" />
          </div>
        </Popover>
        <HoverCard
          open={card}
          onOpenChange={setCard}
          label="Hover Card"
          trigger={<Button variant="raised">Hover Card</Button>}
        >
          <p className="w-48 p-4">Shown while the pointer rests on it.</p>
        </HoverCard>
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
          <Button variant="raised">Hold for a Menu</Button>
        </PopoverMenu>
        <Button variant="raised" onClick={() => setDialog(true)}>
          Dialog
        </Button>
        <Button
          variant="raised"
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
          Toast
        </Button>
      </div>
      <Dialog
        open={dialog}
        onOpenChange={setDialog}
        title="Delete “Work”?"
        description="Its tabs are closed, and can’t be brought back."
        action={{ label: "Delete", onPress: () => {} }}
        keys
      />
      <Toast toast={toast} className="fixed top-4.5 right-4.5 z-30" />
    </Section>
  );
}

function Icons() {
  return (
    <Section title="Icons">
      <div className="grid grid-cols-[auto_repeat(4,1fr)] items-center gap-x-6 gap-y-4">
        <span />
        {GLYPH_SIZES.map((size) => (
          <span key={size} className="text-caption text-fg-3">
            {size}px
          </span>
        ))}
        {GLYPH_WEIGHTS.map((weight) => (
          <Fragment key={weight}>
            <span className="text-caption text-fg-3">{weight}</span>
            {GLYPH_SIZES.map((size) => (
              <span key={size} className="flex items-center gap-2">
                {GLYPHS.map((icon, index) => (
                  <Glyph key={index} icon={icon} size={size} weight={weight} />
                ))}
              </span>
            ))}
          </Fragment>
        ))}
      </div>
    </Section>
  );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-4">
      <h2 className="text-subtitle font-semibold text-fg-3">{title}</h2>
      {children}
    </section>
  );
}

// A size of type, with how large the theme makes it here.
function TypeSample({ className }: { className: string }) {
  const sample = useRef<HTMLSpanElement>(null);
  const [size, setSize] = useState("");
  useLayoutEffect(() => setSize(getComputedStyle(sample.current!).fontSize), []);
  return (
    <div className="flex items-baseline justify-between gap-4">
      <span ref={sample} className={className}>
        Spaces keep separate sets of tabs.
      </span>
      <span className="shrink-0 text-caption text-fg-3">
        {nameOf(className)} · {size}
      </span>
    </div>
  );
}

// A sample with its name under it, as the CSS or the component names it, and
// what it is for.
function Labelled({ name, use, children }: { name: string; use?: string; children: ReactNode }) {
  return (
    <div className="flex flex-col items-start gap-1.5">
      {children}
      <span className="text-caption text-fg-3">
        {name}
        {use && ` · ${use}`}
      </span>
    </div>
  );
}
