// The Library, which takes the sidebar's place while it is open: a rail of
// what it holds (profiles, spaces, boosts, downloads) under the window's
// buttons, with the Settings window's button at its foot, and the list of
// the one chosen, with a field to search it (and for the downloads, a filter
// by profile), and the default browser's card under it (default-browser.tsx).

import { ArrowDownToLine, CircleUserRound, Orbit, Search, Settings } from "lucide-react";
import { motion, type MotionValue, useTransform } from "motion/react";
import { type ReactNode, useEffect, useRef, useState } from "react";
import { FilterBar, FilterButton, useDownloadsFilter } from "./downloads-filter";
import { BackIcon } from "@/components/icons/icons";
import { FOOTER_BUTTON, FooterPlus } from "@/features/sidebar/footer-button";
import { Button } from "@/components/ui/button/button";
import { Glyph, type Icon } from "@/components/ui/glyph";
import { useKeyboardWhile } from "@/hooks/use-keyboard-while";
import { hasApp } from "@/ipc/link";
import { analytics, settings } from "@/ipc/client";
import {
  createProfile,
  deleteProfile,
  openProfileWindow,
  reloadProfiles,
  renameProfile,
  useProfiles
} from "@/stores/profiles";
import { deleteSpace, reloadSpaces, updateSpace, useSpaces } from "@/stores/spaces";
import { useSpace } from "@/stores/space";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { logFailure } from "@/utils/log";
import { hasNativeWindowButtons } from "@/utils/platform";
import { DefaultBrowserCard } from "./default-browser";
import { LIBRARY_RAIL, type LibraryMotion, listClip, listShift, RAIL_PANEL, railShift, sidebarShift } from "./motion";
import { CreateDialog } from "./profile-dialogs";
import { type Section, SectionList } from "./sections";

/** Each section, with what its search field says and, where the Library makes one, its New button. */
const sections: { id: Section; name: string; icon: Icon; search: string; create?: string }[] = [
  {
    id: "spaces",
    name: strings.library.spaces.name,
    icon: Orbit,
    search: strings.library.spaces.search,
    create: strings.library.spaces.create
  },
  {
    id: "profiles",
    name: strings.library.profiles.name,
    icon: CircleUserRound,
    search: strings.library.profiles.search,
    create: strings.library.profiles.create
  },
  {
    id: "downloads",
    name: strings.library.downloads.name,
    icon: ArrowDownToLine,
    search: strings.library.downloads.search
  }
];
const DEFAULT_SECTION: Section = "spaces";

export type LibraryProps = {
  open: boolean;
  onClose: () => void;
  /** The list's, past the rail: as wide as the docked sidebar's content. */
  width: number;
  /** Its steps in and out, which the sidebar and the window's buttons follow too. */
  motion: LibraryMotion;
  /** How far above it the sidebar's floating panel shows, which its rail lines (sidebar/motion.ts). */
  overhang: MotionValue<number>;
  /** The last request to open it at a section. */
  reveal: LibraryReveal | null;
};

/** A section to open at, and of the downloads, one of them. Each request is a new object, even for the same section. */
export type LibraryReveal = { section: "spaces" } | { section: "downloads"; download: string | null };

export function Library({ open, onClose, width, motion: steps, overhang, reveal }: LibraryProps) {
  const [section, setSection] = useState<Section>(DEFAULT_SECTION);
  // The download it was opened at, until another section is chosen.
  const [revealed, setRevealed] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  // The row chosen in the list, which the "+" of the spaces starts from.
  const [selected, setSelected] = useState<string | null>(null);
  // The dialog of a new profile, which stays set as it closes, for its exit;
  // `serial` makes each opening a dialog of its own.
  const [newProfile, setNewProfile] = useState<{ open: boolean; serial: number } | null>(null);
  const serial = useRef(0);
  const { list: profiles, failed } = useProfiles();
  const spaces = useSpaces();
  // Read again as soon as any of it shows, so a reading that failed is tried
  // again: a swipe draws it before it is open.
  useEffect(() => {
    if (!steps.present || !hasApp) return;
    void reloadProfiles();
    void reloadSpaces();
  }, [steps.present]);
  const filter = useDownloadsFilter(profiles);
  const { startNewSpace } = useSpace();
  const shown = sections.find(({ id }) => id === section)!;
  const railX = useTransform(() => railShift(steps));
  const railTop = useTransform(() => -overhang.get());
  const listX = useTransform(() => listShift(steps));
  const clipPath = useTransform(() => listClip(steps));
  // Out past the window's edge, it is hidden: its panel's edge would show.
  const railVisibility = useTransform(() => (steps.rail.get() === 0 ? "hidden" : "visible"));

  // Each section shown while it is open.
  useEffect(() => {
    if (open && hasApp) analytics.record({ event: "library_opened", section }).catch(logFailure);
  }, [open, section]);

  // Escape closes it, as it does a sheet.
  useEffect(() => {
    if (!open) return;
    const close = (event: KeyboardEvent) => event.key === "Escape" && !event.defaultPrevented && onClose();
    addEventListener("keydown", close);
    return () => removeEventListener("keydown", close);
  }, [open]);

  // Escape reaches it however it was opened.
  const root = useRef<HTMLDivElement>(null);
  useKeyboardWhile(open, root);

  const choose = (id: Section) => {
    setSection(id);
    setQuery("");
    setSelected(null);
    setRevealed(null);
    filter.reset();
  };
  // Gone to as it is drawn, not in an effect, so the section it opens at is
  // the first it shows, and the one counted.
  const [seen, setSeen] = useState<LibraryReveal | null>(null);
  if (reveal && reveal !== seen) {
    setSeen(reveal);
    choose(reveal.section);
    if (reveal.section === "downloads") setRevealed(reveal.download);
  }

  return (
    // Closed, it is not laid out at all: its box, over the sidebar's and
    // after it, would make the whole sidebar a drag region of the window,
    // which pointer-events and inert do not change.
    <div
      ref={root}
      tabIndex={-1}
      inert={!open}
      className={cn("absolute inset-0 outline-none", !steps.present && "hidden")}
    >
      {/* A panel of its own from the window's edge, past the sidebar's left
          padding, a little lighter than the window. */}
      <motion.nav
        aria-label={strings.library.panel.label}
        // Up to the panel's top, with its buttons left where they are.
        style={{ x: railX, visibility: railVisibility, width: RAIL_PANEL, top: railTop, paddingTop: overhang }}
        className="absolute inset-y-0 -left-2 flex flex-col bg-fill/45"
      >
        {/* Room for movable native window buttons on macOS. */}
        {hasNativeWindowButtons() && <div className="h-11 shrink-0" />}
        <div className="flex flex-1 flex-col justify-center gap-2.5 px-1.5">
          {sections.map(({ id, name, icon: Icon }) => (
            <Button
              key={id}
              shape="none"
              pressed={id === section}
              aria-current={id === section ? "page" : undefined}
              onPointerDown={(event) => event.button === 0 && choose(id)}
              className="flex h-16.5 flex-col items-center justify-center gap-1.5 rounded-field"
            >
              <span className={id === section ? "glyph-1" : "glyph-2"}>
                <Glyph icon={Icon} size={22} weight="light" />
              </span>
              <span className={cn("text-caption font-semibold", id === section ? "text-fg" : "text-fg-2")}>{name}</span>
            </Button>
          ))}
        </div>
        {/* Back where the sidebar's Library button was, so it is still
            under the pointer, and Settings across from it. */}
        <div className="flex h-12.5 shrink-0 items-center justify-between px-2">
          <Button
            variant="quiet"
            icon={BackIcon}
            label={strings.library.panel.close}
            className={FOOTER_BUTTON}
            onClick={onClose}
          />
          <Button
            variant="quiet"
            icon={Settings}
            label={strings.library.panel.settings}
            className={FOOTER_BUTTON}
            onClick={() => {
              if (hasApp) settings.showWindow().catch(logFailure);
            }}
          />
        </div>
      </motion.nav>

      <motion.div
        style={{ x: listX, clipPath, opacity: steps.list, left: LIBRARY_RAIL, width }}
        className="absolute inset-y-0 flex flex-col pl-2.5"
      >
        {/* As tall as the address field, and as far down as the window's
            buttons beside it (BUTTONS_ON_RAIL in motion.ts). */}
        <div className="@container/search flex shrink-0 gap-1.5 pt-2">
          {/* min-w-0: a text field is as wide as its own size at least, and
              would push the Filter button past the sidebar's edge. */}
          <label className="no-drag flex h-9 min-w-0 flex-1 items-center gap-2 rounded-field bg-fill px-3 text-fg-2">
            <Glyph icon={Search} size={13} className="shrink-0 glyph-2" />
            <input
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              onKeyDown={(event) => {
                // The first Escape clears the search; the next closes the Library.
                if (event.key === "Escape" && query) {
                  event.preventDefault();
                  setQuery("");
                }
              }}
              placeholder={shown.search}
              spellCheck={false}
              className="min-w-0 flex-1 bg-transparent text-fg outline-none placeholder:text-fg-3"
            />
          </label>
          {section === "downloads" && <FilterButton filter={filter} />}
        </div>
        {section === "downloads" && <FilterBar filter={filter} />}

        <SectionList
          key={section}
          section={section}
          selected={selected}
          onSelect={setSelected}
          query={query.trim().toLowerCase()}
          profiles={profiles}
          failed={failed}
          onReload={reloadProfiles}
          spaces={spaces.list}
          spacesFailed={spaces.failed}
          onReloadSpaces={reloadSpaces}
          onUpdateSpace={updateSpace}
          onDeleteSpace={deleteSpace}
          onOpenWindow={openProfileWindow}
          onRename={renameProfile}
          onDelete={deleteProfile}
          revealedDownload={revealed}
          downloadsProfile={filter.profile?.id ?? null}
        />

        {/* Under the list, not in it, so it stays as the section changes. */}
        <DefaultBrowserCard />

        <div className="flex h-12.5 shrink-0 items-center justify-end">
          {/* Downloads are not made here. */}
          {shown.create && (
            <Button
              variant="quiet"
              icon={<FooterPlus />}
              label={shown.create}
              className={FOOTER_BUTTON}
              // There is no list to add to until it has been read; a space is
              // made in a profile, so it needs both.
              disabled={(section === "profiles" && !profiles) || (section === "spaces" && !(profiles && spaces.list))}
              onClick={() => {
                // In the sidebar, in the profile of the space that is chosen, if one is.
                if (section === "spaces") {
                  const chosen = spaces.list?.find(({ id }) => String(id) === selected);
                  onClose();
                  startNewSpace(chosen?.profile);
                }
                if (section === "profiles") setNewProfile({ open: true, serial: ++serial.current });
                // Boosts are not made yet.
              }}
            />
          )}
        </div>
        {newProfile && (
          <CreateDialog
            key={newProfile.serial}
            open={newProfile.open}
            onOpenChange={(open) => setNewProfile({ ...newProfile, open })}
            onCreate={createProfile}
          />
        )}
      </motion.div>
    </div>
  );
}

/**
 * The sidebar's content, which makes way for the Library while it is open:
 * kept as it was, and hidden rather than transparent once it has gone. It
 * keeps its `width` as the rail widens the sidebar, so it doesn't stretch.
 */
export function MakesWay({
  open,
  width,
  motion: steps,
  children
}: {
  open: boolean;
  width: number;
  motion: LibraryMotion;
  children: ReactNode;
}) {
  const x = useTransform(() => sidebarShift(steps));
  const visibility = useTransform(() => (steps.sidebar.get() === 0 ? "hidden" : "visible"));
  return (
    <motion.div inert={open} style={{ width, opacity: steps.sidebar, x, visibility }} className="h-full">
      {children}
    </motion.div>
  );
}
