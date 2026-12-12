// The Settings window (src/main/settings/window.rs): a sidebar of panes
// (pane-list.tsx) under a search field, and the one chosen beside it, drawn
// as the platform's own settings are (components/settings/). A search keeps
// the panes it finds by section, pane name or setting. It is light or dark
// as the system is, with its controls in the system's accent colour, and
// opens on General.

import { useState } from "react";
import { SettingsFrame } from "@/components/settings/frame";
import {
  MoreSettings,
  Sidebar,
  SidebarEmpty,
  SidebarItem,
  SidebarSearch,
  SidebarSection
} from "@/components/settings/sidebar";
import { HistoryButtons } from "@/components/ui/history-buttons";
import { TooltipProvider } from "@/components/ui/tooltip";
import { useSettings } from "@/state/settings";
import { useShowWindow, useSystemWindowTheme } from "@/state/window";
import { strings } from "@/strings";
import { openSettingsLink } from "./links";
import type { Pane } from "./pane";
import { FIRST_PANE, searchSettings } from "./pane-list";

function openMoreSettings() {
  openSettingsLink("chromium");
}

export function SettingsWindow() {
  const settings = useSettings();
  const theme = useSystemWindowTheme();
  const [{ panes, index }, setHistory] = useState({ panes: [FIRST_PANE], index: 0 });
  const pane = panes[index];
  const [query, setQuery] = useState("");
  // Once the settings and the accent colour are known, so it never opens on
  // the defaults, nor in the wrong colour.
  useShowWindow((settings.read || settings.failed) && theme.ready);

  const { sections, matchesMore } = searchSettings(query, settings.read ? settings.values.channel : undefined);
  const first = sections[0]?.panes[0];
  const submit = () => {
    if (first) choose(first);
    else if (matchesMore) openMoreSettings();
  };
  const visible = (item: Pane) => sections.some((section) => section.panes.some((each) => each.id === item.id));

  // Choosing a different pane after Back replaces the panes ahead of it.
  const choose = (next: Pane) => {
    if (next.id === pane.id) return;
    setHistory({ panes: [...panes.slice(0, index + 1), next], index: index + 1 });
  };
  const go = (to: number) => {
    if (!visible(panes[to])) setQuery("");
    setHistory({ panes, index: to });
  };

  // Keep the first result reachable by Tab when the search hides the current pane.
  const tabStop = visible(pane) ? pane : first;

  return (
    <TooltipProvider>
      <SettingsFrame
        label={strings.settings.window.title}
        pane={pane.id}
        search={<SidebarSearch value={query} onChange={setQuery} onSubmit={submit} />}
        navigation={
          <HistoryButtons
            onBack={index > 0 ? () => go(index - 1) : undefined}
            onForward={index + 1 < panes.length ? () => go(index + 1) : undefined}
          />
        }
        title={pane.name}
        sidebarFooter={<MoreSettings onOpen={openMoreSettings} matched={matchesMore} />}
        sidebar={
          !first && !matchesMore ? (
            <SidebarEmpty />
          ) : (
            <Sidebar>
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
        <pane.Content settings={settings} />
      </SettingsFrame>
    </TooltipProvider>
  );
}
