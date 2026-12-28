// The Library's sections: what its rail says of each, and the list each shows
// in the middle, the spaces', the profiles' or the downloads'.

import { ArrowDownToLine, CircleUserRound, Orbit } from "lucide-react";
import type { Icon } from "@/components/ui/glyph";
import { strings } from "@/strings";
import { DownloadsSection } from "./downloads-section";
import { Profiles } from "./profiles";
import type { ListProps } from "./rows";
import { Spaces } from "./spaces";

export type Section = "profiles" | "spaces" | "downloads";

/** Each section, with what its search field says and, where the Library makes one, its New button. */
export const sections: { id: Section; name: string; icon: Icon; search: string; create?: string }[] = [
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

/** The section's list, searched by `query`, which is lowercased. */
export function SectionList({
  section,
  revealedDownload,
  downloadsProfile,
  ...list
}: ListProps & {
  section: Section;
  /** The download the Library was opened at, if one was. */
  revealedDownload: string | null;
  /** The profile the downloads are filtered to, if one is chosen. */
  downloadsProfile: string | null;
}) {
  return (
    <div className="-mr-2 mt-1.75 min-h-0 flex-1 overflow-y-auto pr-2 scrollbar-none">
      {section === "profiles" && <Profiles {...list} />}
      {section === "spaces" && <Spaces {...list} />}
      {section === "downloads" && (
        <DownloadsSection query={list.query} profile={downloadsProfile} revealed={revealedDownload} />
      )}
    </div>
  );
}
