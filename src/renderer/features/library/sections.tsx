// The Library's list for a section: the profiles', the spaces' and the
// downloads'.

import { DownloadsSection } from "./downloads-section";
import { Profiles, type ProfilesProps } from "./profiles";
import { Spaces, type SpacesProps } from "./spaces";

export type Section = "profiles" | "spaces" | "downloads";

export type SectionListProps = ProfilesProps &
  SpacesProps & {
    section: Section;
    /** Lowercased. */
    query: string;
    /** The row chosen, by its ID; the app's rows are the section's own. */
    selected: string | null;
    onSelect: (id: string | null) => void;
    /** The download the Library was opened at, if one was. */
    revealedDownload: string | null;
    /** The profile the downloads are filtered to, if one is chosen. */
    downloadsProfile: string | null;
  };

/** The section's list, searched by `query`. */
export function SectionList({
  section,
  query,
  selected,
  onSelect,
  spaces,
  spacesFailed,
  onReloadSpaces,
  onUpdateSpace,
  onDeleteSpace,
  revealedDownload,
  downloadsProfile,
  ...profileProps
}: SectionListProps) {
  const list =
    section === "profiles" ? (
      <Profiles {...profileProps} spaces={spaces} query={query} selected={selected} onSelect={onSelect} />
    ) : section === "spaces" ? (
      <Spaces
        query={query}
        selected={selected}
        onSelect={onSelect}
        profiles={profileProps.profiles}
        spaces={spaces}
        failed={profileProps.failed || spacesFailed}
        onReload={() => {
          profileProps.onReload();
          onReloadSpaces();
        }}
        onUpdateSpace={onUpdateSpace}
        onDeleteSpace={onDeleteSpace}
      />
    ) : (
      <DownloadsSection query={query} profile={downloadsProfile} revealed={revealedDownload} />
    );
  return <div className="-mr-2 mt-1.75 min-h-0 flex-1 overflow-y-auto pr-2 scrollbar-none">{list}</div>;
}
