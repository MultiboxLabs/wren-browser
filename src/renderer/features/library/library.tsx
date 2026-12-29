// The Library, which takes the sidebar's place while it is open: a rail of
// what it holds (profiles, spaces, downloads) under the window's
// buttons, with the Settings window's button at its foot, and the list of
// the one chosen, with a field to search it (and for the downloads, a filter
// by profile), and the default browser's card under it (default-browser.tsx).

import { motion, type MotionValue, useTransform } from "motion/react";
import { useEffect, useRef, useState } from "react";
import { Button } from "@/components/ui/button/button";
import { FOOTER_BUTTON, FooterPlus } from "@/features/sidebar/footer-button";
import { useMakingSpace } from "@/features/space/space-provider";
import { useKeyboardWhile } from "@/hooks/use-keyboard-while";
import { useOpening } from "@/hooks/use-opening";
import { analytics, hasApp } from "@/ipc";
import { useCheckDownloadFiles } from "@/stores/downloads";
import { reloadProfiles, useProfiles } from "@/stores/profiles";
import { reloadSpaces, useSpaces } from "@/stores/spaces";
import { cn } from "@/utils/cn";
import { logFailure } from "@/utils/log";
import { DefaultBrowserCard } from "./default-browser";
import { FilterBar, FilterButton, useDownloadsFilter } from "./downloads-filter";
import { LIBRARY_RAIL, type LibraryMotion, listClip, listShift } from "./motion";
import { CreateDialog } from "./profile-dialogs";
import { LibraryRail } from "./rail";
import { SearchField } from "@/components/ui/search-field";
import { type Section, SectionList, sections } from "./sections";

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
  const newProfile = useOpening<null>();
  const { list: profiles } = useProfiles();
  const { list: spaces } = useSpaces();
  // Read again as soon as any of it shows, so a reading that failed is tried
  // again: a swipe draws it before it is open.
  useEffect(() => {
    if (!steps.present || !hasApp) return;
    void reloadProfiles();
    void reloadSpaces();
  }, [steps.present]);
  useCheckDownloadFiles(steps.present && section === "downloads");
  const filter = useDownloadsFilter(profiles);
  const { startNewSpace } = useMakingSpace();
  const shown = sections.find(({ id }) => id === section)!;
  const listX = useTransform(() => listShift(steps));
  const clipPath = useTransform(() => listClip(steps));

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
      <LibraryRail section={section} onChoose={choose} onClose={onClose} motion={steps} overhang={overhang} />

      <motion.div
        style={{ x: listX, clipPath, opacity: steps.list, left: LIBRARY_RAIL, width }}
        className="absolute inset-y-0 flex flex-col pl-2.5"
      >
        {/* As tall as the address field, and as far down as the window's
            buttons beside it (BUTTONS_ON_RAIL in motion.ts). */}
        <div className="@container/search flex shrink-0 gap-1.5 pt-2">
          <SearchField value={query} onChange={setQuery} label={shown.search} className="flex-1" />
          {section === "downloads" && <FilterButton filter={filter} />}
        </div>
        {section === "downloads" && <FilterBar filter={filter} />}

        <SectionList
          key={section}
          section={section}
          selected={selected}
          onSelect={setSelected}
          query={query.trim().toLowerCase()}
          revealedDownload={revealed}
          downloadsProfile={filter.profile?.id ?? null}
        />

        {/* Under the list, not in it, so it stays as the section changes. */}
        <DefaultBrowserCard />

        <div className="flex h-12.5 shrink-0 items-center justify-end">
          {/* Downloads are not made here. */}
          {shown.create && (
            <Button
              icon={<FooterPlus />}
              label={shown.create}
              className={FOOTER_BUTTON}
              // There is no list to add to until it has been read; a space is
              // made in a profile, so it needs both.
              disabled={(section === "profiles" && !profiles) || (section === "spaces" && !(profiles && spaces))}
              onClick={() => {
                // In the sidebar, in the profile of the space that is chosen, if one is.
                if (section === "spaces") {
                  const chosen = spaces?.find(({ id }) => String(id) === selected);
                  onClose();
                  startNewSpace(chosen?.profile);
                }
                if (section === "profiles") newProfile.show(null);
              }}
            />
          )}
        </div>
        {newProfile.opening && (
          <CreateDialog
            key={newProfile.opening.key}
            open={newProfile.opening.open}
            onOpenChange={(open) => !open && newProfile.close()}
          />
        )}
      </motion.div>
    </div>
  );
}
