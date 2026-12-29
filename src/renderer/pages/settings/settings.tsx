// The Settings window (src/main/features/settings/window.rs): a sidebar of panes
// (pane-list.tsx) under a search field, and the one chosen beside it, drawn
// as the platform's own settings are. A search keeps
// the panes it finds by section, pane name or setting. It is light or dark
// as the system is, with its controls in the system's accent colour, and
// opens on General. A pane can open a page of its own in its place, such as
// About's Acknowledgements, and Back and Forward go through both.

import { useState } from "react";
import { type PageMotion, SettingsFrame } from "./frame";
import { MoreSettings, Sidebar, SidebarEmpty, SidebarItem, SidebarSearch, SidebarSection } from "./sidebar";
import { HistoryButtons } from "./history-buttons";
import { TooltipProvider } from "@/components/ui/tooltip/tooltip";
import { useQuitWarning } from "@/pages/settings/quit-warning";
import { useSettings } from "@/stores/settings";
import { partsOf } from "@/features/window/layout-mode";
import { canHaveTopBar } from "@/features/window/window-buttons";
import { useShowWindow } from "@/hooks/use-show-window";
import { useSystemWindowTheme } from "@/features/window/theme";
import { useWindowCorner } from "@/features/window/window-corner";
import { SettingsPerf } from "@/perf/mount";
import { strings } from "@/strings";
import { openSettingsLink } from "./links";
import type { Page, Pane } from "./pane";
import { FIRST_PANE, searchSettings } from "./pane-list";

function openMoreSettings() {
  openSettingsLink("chromium");
}

/** Where the window has been: a pane, or a page that pane opened. */
type Visit = { pane: Pane; page?: Page };

/** Where the window has been, where it is now, and how it came there. */
type History = { visits: Visit[]; index: number; motion?: PageMotion };

/** Into a page from its pane is a push, and out of it to the pane a pop. Between panes nothing moves. */
function motionBetween(from: Visit, to: Visit): PageMotion | undefined {
  if (from.pane.id !== to.pane.id) return undefined;
  if (to.page && !from.page) return "push";
  if (from.page && !to.page) return "pop";
  return undefined;
}

export function SettingsWindow() {
  const settings = useSettings();
  const quitWarning = useQuitWarning();
  const theme = useSystemWindowTheme();
  useWindowCorner(settings.values.windowRadiusOffset);
  const [{ visits, index, motion }, setHistory] = useState<History>({ visits: [{ pane: FIRST_PANE }], index: 0 });
  const { pane, page } = visits[index];
  const shown = page ?? pane;
  const [query, setQuery] = useState("");
  // Once the settings, quit warning support and the accent colour are known,
  // so it never opens on the defaults, nor flickers or shows the wrong colour.
  useShowWindow(settings.ready && theme.ready && quitWarning.state !== null);

  const { sections, matchesMore } = searchSettings(query, settings.read ? settings.values.channel : undefined, {
    quitWarning: quitWarning.state?.supported ?? false,
    topBar: canHaveTopBar(settings.values.layoutMode),
    sidebar: partsOf(settings.values.layoutMode).sidebar,
    marginsOptional: partsOf(settings.values.layoutMode).marginsOptional
  });
  const listed = sections.flatMap(({ panes }) => panes);
  const first = listed[0];
  const submit = () => {
    if (first) choose(first);
    else if (matchesMore) openMoreSettings();
  };
  const visible = (item: Pane) => listed.some((each) => each.id === item.id);

  // Going somewhere new after Back replaces the visits ahead of it.
  const visit = (next: Visit) => {
    setHistory({
      visits: [...visits.slice(0, index + 1), next],
      index: index + 1,
      motion: motionBetween(visits[index], next)
    });
  };
  // Choosing the pane a page is open on goes back up to the pane.
  const choose = (next: Pane) => {
    if (next.id !== pane.id || page) visit({ pane: next });
  };
  const open = (next: Page) => visit({ pane, page: next });
  const go = (to: number) => {
    if (!visible(visits[to].pane)) setQuery("");
    setHistory({ visits, index: to, motion: motionBetween(visits[index], visits[to]) });
  };

  // Keep the first result reachable by Tab when the search hides the current pane.
  const tabStop = visible(pane) ? pane : first;

  return (
    <TooltipProvider>
      <SettingsPerf />
      <SettingsFrame
        label={strings.settings.window.panes}
        pane={shown.id}
        motion={motion}
        search={<SidebarSearch value={query} onChange={setQuery} onSubmit={submit} />}
        navigation={
          <HistoryButtons
            onBack={index > 0 ? () => go(index - 1) : undefined}
            onForward={index + 1 < visits.length ? () => go(index + 1) : undefined}
          />
        }
        title={shown.name}
        sidebarFooter={<MoreSettings onOpen={openMoreSettings} matched={matchesMore} />}
        sidebar={
          !first && !matchesMore ? (
            <SidebarEmpty />
          ) : (
            <Sidebar shown={[pane, ...listed].map(({ id }) => id).join()}>
              {sections.map((section) => (
                <SidebarSection key={section.label ?? FIRST_PANE.id} label={section.label}>
                  {section.panes.map((each) => (
                    <SidebarItem
                      key={each.id}
                      icon={<each.Icon />}
                      label={each.name}
                      selected={each.id === pane.id}
                      tabStop={each.id === tabStop?.id}
                      onSelect={() => choose(each)}
                    />
                  ))}
                </SidebarSection>
              ))}
            </Sidebar>
          )
        }
      >
        <shown.Content settings={settings} quitWarning={quitWarning} open={open} />
      </SettingsFrame>
    </TooltipProvider>
  );
}
