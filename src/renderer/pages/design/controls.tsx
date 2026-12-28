// The rest of the shared controls (components/ui) that wren://design shows, each
// in each of its kinds and as it is used: what chooses, what is typed in, lists,
// and small marks.

import { File, RotateCw } from "lucide-react";
import { useState } from "react";
import { AdsIcon, FreshIcon, ShieldIcon } from "@/components/icons/option-icons";
import { WrenTile } from "@/components/icons/tile-icon";
import { Button } from "@/components/ui/button/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Glyph } from "@/components/ui/glyph";
import { Keycap } from "@/components/ui/keycap";
import { ListRow } from "@/components/ui/list-row";
import { Loading } from "@/components/ui/loading";
import { Menu } from "@/components/ui/menu/menu";
import { OptionCard, OptionRow } from "@/components/ui/option";
import { RadioGroup } from "@/components/ui/radio-group";
import { ResizeHandle } from "@/components/ui/resize-handle";
import { ScrollArea } from "@/components/ui/scroll-area";
import { SearchField } from "@/components/ui/search-field";
import { Segmented } from "@/components/ui/segmented";
import { Slider } from "@/components/ui/slider/slider";
import { Switch } from "@/components/ui/switch/switch";
import { TextField } from "@/components/ui/text-field";
import { Named, Spec } from "./spec";

type Sort = "name" | "date" | "size";

const SORTS: { id: Sort; label: string }[] = [
  { id: "name", label: "Name" },
  { id: "date", label: "Date Added" },
  { id: "size", label: "Size" }
];

export function Choices() {
  const [on, setOn] = useState(true);
  const [checked, setChecked] = useState(true);
  const [unchecked, setUnchecked] = useState(false);
  const [sort, setSort] = useState<Sort>("name");
  const [ads, setAds] = useState("block");
  const [from, setFrom] = useState("wren");
  const [offset, setOffset] = useState(4);
  return (
    <>
      <Spec name="Switch" use="Turns a setting on or off at once.">
        <label className="flex items-center gap-2">
          <Switch checked={on} onCheckedChange={setOn} />
          Block Ads
        </label>
        <span className="flex items-center gap-2 text-fg-3">
          <Switch label="Disabled, on" checked onCheckedChange={() => {}} disabled />
          <Switch label="Disabled, off" checked={false} onCheckedChange={() => {}} disabled />
          Disabled
        </span>
      </Spec>
      <Spec name="Checkbox" use="Goes with something else, such as a dialog’s answer.">
        <Checkbox checked={checked} onCheckedChange={setChecked}>
          Show Bookmarks
        </Checkbox>
        <Checkbox checked={unchecked} onCheckedChange={setUnchecked}>
          Don’t ask again
        </Checkbox>
      </Spec>
      <Spec name="OptionCard" use="A radio button with room to say what it means. The arrow keys choose.">
        <RadioGroup label="Ads" value={ads} onChange={setAds} className="flex w-full max-w-125 flex-col gap-3">
          <OptionCard
            icon={<ShieldIcon />}
            title="Block Ads"
            note="Recommended"
            body="Pages load faster, and fewer sites follow you."
            value="block"
          />
          <OptionCard icon={<AdsIcon />} title="Show Ads" body="Pages look as their sites made them." value="show" />
        </RadioGroup>
      </Spec>
      <Spec name="OptionRow" use="A radio button in a list.">
        <RadioGroup label="Start from" value={from} onChange={setFrom} className="flex w-full max-w-125 flex-col gap-2">
          <OptionRow icon={<WrenTile size={36} />} name="Another Wren" detail="3 profiles" value="wren" />
          <OptionRow icon={<FreshIcon size={36} />} name="Start Fresh" value="fresh" />
        </RadioGroup>
      </Spec>
      <Spec name="Segmented" use="A few views, all of their names in sight.">
        <Segmented
          label="Sort"
          options={SORTS.map(({ id, label }) => ({ value: id, label }))}
          value={sort}
          onChange={setSort}
        />
      </Spec>
      <Spec name="Menu" use="One of several, or commands.">
        <Menu
          trigger={<Button variant="filled">Sort by {SORTS.find(({ id }) => id === sort)?.label}</Button>}
          items={SORTS}
          checked={sort}
          onSelect={setSort}
          commands={[{ label: "Reset", onSelect: () => setSort("name") }]}
        />
      </Spec>
      <Spec name="Slider" use="A number in a range. It catches on its ticks.">
        <div className="w-70">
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
        <span className="text-fg-2 tabular-nums">{offset}</span>
      </Spec>
    </>
  );
}

export function Fields() {
  const [search, setSearch] = useState("Work");
  const [empty, setEmpty] = useState("");
  return (
    <>
      <Spec name="TextField" use="A name, or an address." className="items-start">
        <Named name="empty">
          <TextField placeholder="Name" className="w-44" />
        </Named>
        <Named name="filled">
          <TextField aria-label="Name" defaultValue="Personal" className="w-44" />
        </Named>
        <Named name="disabled">
          <TextField placeholder="Name" disabled className="w-44" />
        </Named>
      </Spec>
      <Spec name="SearchField" use="Searches what is beside it. Escape clears it first." className="items-start">
        <Named name="empty">
          <SearchField value={empty} onChange={setEmpty} label="Search" placeholder="Search…" className="w-56" />
        </Named>
        <Named name="filled">
          <SearchField value={search} onChange={setSearch} label="Search" placeholder="Search…" className="w-56" />
        </Named>
      </Spec>
    </>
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
const MONTHS = Array.from({ length: 12 }, (_, month) =>
  new Date(2026, month).toLocaleDateString("en-GB", { month: "long" })
);

export function Lists() {
  const [profile, setProfile] = useState("Work");
  const [download, setDownload] = useState("");
  const [width, setWidth] = useState(200);
  return (
    <>
      <Spec
        name="ListRow"
        use="A tile, a name with a line under it, and what it has at its end."
        className="items-start"
      >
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
      </Spec>
      <Spec name="ScrollArea" use="A list with a thin scrollbar over its edge, shown as it scrolls.">
        <ScrollArea
          className="h-36 w-65 overflow-hidden rounded-field bg-fill [--scroll-thumb:var(--fg-4)]"
          viewportClassName="size-full"
        >
          <div className="flex flex-col gap-3 p-3">
            {MONTHS.map((month) => (
              <span key={month}>{month}</span>
            ))}
          </div>
        </ScrollArea>
      </Spec>
      <Spec name="ResizeHandle" use="The strip beside a panel. Drag it to resize the panel.">
        <div className="flex h-24">
          <div style={{ width }} className="grid place-items-center rounded-field bg-fill text-fg-2 tabular-nums">
            {width}px
          </div>
          <ResizeHandle
            width={width}
            range={{ min: 120, max: 360 }}
            edge="right"
            grip
            className="w-2.5"
            onResize={setWidth}
          />
        </div>
      </Spec>
    </>
  );
}

export function Marks() {
  return (
    <>
      <Spec name="Keycap" use="The key that presses what it is on.">
        <span className="flex items-center gap-1.5">
          Open <Keycap>⌘O</Keycap>
        </span>
        <span className="flex items-center gap-1.5">
          Cancel <Keycap>esc</Keycap>
        </span>
      </Spec>
      <Spec name="Loading" use="While a list is read, once the wait is long enough to notice.">
        {/* Less the room it keeps above it in a list. */}
        <span className="-mt-10">
          <Loading />
        </span>
      </Spec>
    </>
  );
}
