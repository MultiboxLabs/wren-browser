// A row of the omnibox's list: the page's icon, its title (and
// its address, dim, for one not open in a tab), and, for a new tab, "Switch
// to Tab" on a row that does. One Chromium can forget has a button for it
// while under the pointer. Selected, it is the space's colour, its favicon
// on white.

import {
  AppWindow,
  ArrowDownToLine,
  ArrowRight,
  Calculator,
  Clipboard,
  CodeXml,
  Compass,
  CopyPlus,
  Globe,
  HatGlasses,
  History,
  Import,
  KeyRound,
  Link,
  type LucideIcon,
  Maximize,
  Orbit,
  PictureInPicture2,
  Puzzle,
  RefreshCw,
  Search,
  Settings,
  SlidersHorizontal,
  Star,
  Trash2,
  X,
  Zap
} from "lucide-react";
import { Favicon } from "@/components/icons/favicon";
import { LibraryIcon, SidebarIcon } from "@/components/icons/icons";
import { Button } from "@/components/ui/button/button";
import { Glyph, type Icon } from "@/components/ui/glyph";
import { iconUrl, type OmniboxTarget, type PedalIcon, Suggestion, SuggestionKind } from "@/ipc";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { isDeletable, isOpenTab, type OmniboxItem, type OpenHow, openHowOf, switchesToTab } from "./items";

/** How high a row is, in pixels, by which the list draws those in sight. */
export const ROW_HEIGHT = 46;

export function OmniboxRow({
  item,
  index,
  count,
  target,
  selected,
  onOpen,
  onDelete
}: {
  item: OmniboxItem;
  /** Which of the list's `count` rows it is, said to a screen reader, as those out of sight are not drawn. */
  index: number;
  count: number;
  target: OmniboxTarget;
  selected: boolean;
  /** A click, with ⌘ or ⌥ (or the middle button) for a new tab. */
  onOpen: (how: OpenHow) => void;
  /** A click on the button of a row Chromium can forget (`isDeletable`). */
  onDelete: () => void;
}) {
  // Said only for a new tab: over the address, the narrow list
  // keeps to the titles, though an open tab's still switches.
  const switches = target !== "current" && switchesToTab(item, target);
  const [title, address] = linesOf(item);
  // A favicon sits on white while its row is selected.
  const favicon = item.type === "tab" || (item.type === "suggestion" && item.suggestion.icon !== null);
  return (
    <div
      role="option"
      aria-selected={selected}
      aria-posinset={index + 1}
      aria-setsize={count}
      style={{ height: ROW_HEIGHT }}
      // The field keeps the keyboard.
      onMouseDown={(event) => event.preventDefault()}
      // Opens on release, as a list's row does.
      onClick={(event) => onOpen(openHowOf(event))}
      onAuxClick={(event) => event.button === 1 && onOpen("new-tab")}
      className={cn(
        "group/row flex shrink-0 items-center gap-2.25 rounded-omnibox-row pr-3 pl-2.5 text-omnibox-row font-medium",
        selected ? "bg-omnibox-selected text-white" : "text-palette-fg hover:bg-palette-hover"
      )}
    >
      <span
        className={cn(
          "grid size-6 shrink-0 place-items-center rounded-omnibox-icon",
          selected && favicon && "bg-white"
        )}
      >
        <OmniboxIcon item={item} glyph={selected ? "text-white" : "text-palette-glyph"} />
      </span>
      {/* A long title is kept to two thirds of the row. */}
      <span className="max-w-[64%] min-w-0 truncate">
        {title}
        {address && <span className={selected ? "text-white/80" : "text-palette-dim"}> — {address}</span>}
      </span>
      <span className="flex-1" />
      {item.type === "bang" && (
        <kbd
          className={cn(
            "grid h-6 shrink-0 place-items-center rounded-control px-1.25 font-[inherit]",
            selected ? "bg-white text-omnibox-selected" : "bg-palette-tile text-palette-arrow"
          )}
        >
          !{item.bang.trigger}
        </kbd>
      )}
      {switches && (
        <span className={cn("flex shrink-0 items-center gap-2.25", selected ? "text-white" : "text-palette-dim")}>
          {strings.address.omnibox.switchToTab}
          <span
            className={cn(
              "grid size-6 place-items-center rounded-control",
              selected ? "bg-white text-omnibox-selected" : "bg-palette-tile text-palette-arrow"
            )}
          >
            <Glyph icon={ArrowRight} size={17} />
          </span>
        </span>
      )}
      {isDeletable(item) && (
        <Button
          variant="bare"
          shape="small"
          icon={X}
          iconSize={16}
          // The same under the pointer, where the button's fill shows instead.
          iconTone={selected ? "inherit" : "dim"}
          label={strings.address.omnibox.removeSuggestion}
          // The field keeps the keyboard, where Shift-Delete does the same.
          tabIndex={-1}
          // Pressed alone, without the row around it, which would open.
          onClick={(event) => {
            event.stopPropagation();
            onDelete();
          }}
          className={cn(
            "hidden size-6 group-hover/row:grid",
            selected ? "text-white enabled:hover:bg-white/15 enabled:hover:text-white" : "enabled:hover:bg-palette-tile"
          )}
        />
      )}
    </div>
  );
}

/**
 * A tab's favicon; a suggestion's page's, once Chromium has it; or else a
 * glyph for what a pedal does, or for its kind, in `glyph`'s colour (a text
 * colour class): bright in the field, dim in the list, white on the selected
 * row.
 */
export function OmniboxIcon({ item, glyph }: { item: OmniboxItem; glyph: string }) {
  if (item.type === "bang") return <Glyph icon={Zap} size={15} className={glyph} />;
  if (item.type === "tab") return <Favicon url={item.tab.url} icon={item.tab.favicon} />;
  const { suggestion } = item;
  if (suggestion.icon) {
    return <img aria-hidden src={iconUrl(suggestion.icon)} className="size-4 rounded-favicon object-cover" />;
  }
  const icon = suggestion.pedal ? pedalIcons[suggestion.pedal] : kindIcons[suggestion.kind];
  return <Glyph icon={icon} size={15} className={glyph} />;
}

/** What a row says: its title, and the address after it, if it shows one. */
function linesOf(item: OmniboxItem): [string, string | null] {
  if (item.type === "bang") {
    const { name, query } = item.bang;
    return query
      ? [strings.address.omnibox.searchSite({ name, query }), null]
      : [strings.address.omnibox.goToSite({ name }), null];
  }
  return item.type === "tab" ? [item.tab.title || item.tab.url, null] : suggestionLines(item.suggestion);
}

/**
 * A suggestion's lines: a page's title, then its
 * address, unless it switches to the tab that has it; a search's text; an
 * answer rather than its question.
 */
function suggestionLines(suggestion: Suggestion): [string, string | null] {
  const { contents, description } = suggestion;
  if (suggestion.swap && description) return [description, null];
  if (pageKinds.includes(suggestion.kind) && description) return [description, isOpenTab(suggestion) ? null : contents];
  return [contents, null];
}

const pageKinds: SuggestionKind[] = ["url", "history", "bookmark", "open-tab"];

/** As Wren draws each elsewhere, if it does: the Library's sections and its Settings button, an incognito space. */
const pedalIcons: Record<PedalIcon, Icon> = {
  library: LibraryIcon,
  downloads: ArrowDownToLine,
  spaces: Orbit,
  settings: Settings,
  "developer-tools": CodeXml,
  link: Link,
  extensions: Puzzle,
  window: AppWindow,
  incognito: HatGlasses,
  "mini-wren": PictureInPicture2,
  "duplicate-tab": CopyPlus,
  sidebar: SidebarIcon,
  "full-screen": Maximize,
  import: Import,
  "default-browser": Compass,
  updates: RefreshCw,
  "clear-data": Trash2,
  history: History,
  passwords: KeyRound,
  "site-settings": SlidersHorizontal
};

const kindIcons: Record<SuggestionKind, LucideIcon> = {
  search: Search,
  "search-history": History,
  url: Globe,
  history: History,
  bookmark: Star,
  "open-tab": AppWindow,
  calculator: Calculator,
  clipboard: Clipboard,
  pedal: ArrowRight,
  "app-pedal": ArrowRight,
  other: Puzzle
};
