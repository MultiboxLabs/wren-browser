// The icons wren://design shows: line icons at each weight, Wren's own, the
// ones pages have in tabs, and the tiles. Each file's are read from the file, so
// one added there is shown here.

import { Check, Plus, Search, Star } from "lucide-react";
import { type ComponentType, Fragment } from "react";
import * as wrenIcons from "@/components/icons/icons";
import * as optionIcons from "@/components/icons/option-icons";
import { OWN_PAGE_GLYPHS, PAGE_GLYPHS, PageIcon, SITE_GLYPH } from "@/components/icons/page-icon";
import { TileIcon, TONES, type Tone, WrenTile } from "@/components/icons/tile-icon";
import { Glyph, type GlyphWeight } from "@/components/ui/glyph";
import { Named, Spec } from "./spec";

const WEIGHTS: Record<GlyphWeight, string> = {
  light: "A large one that stands alone",
  regular: "Almost every one",
  medium: "One that must read at a glance",
  bold: "A mark inside a small control"
};
const SIZES = [12, 14, 17, 22];
// A line, a curve and a closed outline.
const SAMPLES = [Plus, Check, Search, Star];

// Every icon a file of icons has, by its name: what else it exports is no icon.
// `muted` is the speaker's alone.
const iconsOf = (file: object) =>
  Object.entries(file).filter(([name]) => name.endsWith("Icon")) as [
    string,
    ComponentType<{ size?: number; muted?: boolean }>
  ][];

const PAGES = { ...PAGE_GLYPHS, ...OWN_PAGE_GLYPHS, site: SITE_GLYPH };

const ICONS = "grid grid-cols-[repeat(auto-fill,minmax(6rem,1fr))] items-start gap-x-4 gap-y-5";

export function Icons() {
  return (
    <>
      <Spec name="Glyph" use="A line icon, as heavy as its size asks, so that icons side by side match.">
        <div className="grid grid-cols-[7.5rem_repeat(4,auto)] items-center gap-x-7 gap-y-4">
          <span />
          {SIZES.map((size) => (
            <span key={size} className="text-caption text-fg-3 tabular-nums">
              {size}px
            </span>
          ))}
          {(Object.keys(WEIGHTS) as GlyphWeight[]).map((weight) => (
            <Fragment key={weight}>
              <span className="flex flex-col gap-0.5 text-caption">
                {weight}
                <span className="text-fg-3">{WEIGHTS[weight]}</span>
              </span>
              {SIZES.map((size) => (
                <span key={size} className="flex items-center gap-1.5">
                  {SAMPLES.map((icon, index) => (
                    <Glyph key={index} icon={icon} size={size} weight={weight} />
                  ))}
                </span>
              ))}
            </Fragment>
          ))}
        </div>
      </Spec>
      <Spec name="Wren’s own" use="Drawn where no line icon says it." className={ICONS}>
        {iconsOf(wrenIcons).map(([name, Icon]) => (
          <Named key={name} name={name.replace(/Icon$/, "")}>
            <span className="flex h-6 items-center">
              <Icon size={18} muted={false} />
            </span>
          </Named>
        ))}
        <Named name="WrenMark">
          <span className="flex h-6 items-center">
            <wrenIcons.WrenMark size={20} />
          </span>
        </Named>
      </Spec>
      <Spec name="PageIcon" use="For Chromium’s pages and Wren’s in tabs, and a site with no icon." className={ICONS}>
        {Object.entries(PAGES).map(([name, glyph]) => (
          <Named key={name} name={name}>
            <span className="flex h-6 items-center">
              <PageIcon glyph={glyph} size={18} />
            </span>
          </Named>
        ))}
      </Spec>
      <Spec name="Tile icons" use="For an option or a setting, beside apps’ icons." className={ICONS}>
        <Named name="WrenTile">
          <WrenTile size={44} />
        </Named>
        {iconsOf(optionIcons).map(([name, Icon]) => (
          <Named key={name} name={name.replace(/Icon$/, "")}>
            <Icon size={44} />
          </Named>
        ))}
      </Spec>
      <Spec name="Tile tones" use="The colours a tile takes." className={ICONS}>
        {(Object.keys(TONES) as Extract<Tone, string>[]).map((tone) => (
          <Named key={tone} name={tone}>
            <TileIcon tone={tone} size={44} />
          </Named>
        ))}
      </Spec>
    </>
  );
}
