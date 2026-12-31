// The Browser Visualiser (src/main/features/visualiser.rs): a live tree of
// every window, the Browsers in it and their tabs, with what is wrong above it
// and all there is to know of the one selected beside it.

import { Check, Copy, Pause, Play, TriangleAlert } from "lucide-react";
import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button/button";
import { Glyph } from "@/components/ui/glyph";
import { ScrollArea } from "@/components/ui/scroll-area";
import { SearchField } from "@/components/ui/search-field";
import { TooltipProvider } from "@/components/ui/tooltip/tooltip";
import { placeNativeButtons } from "@/features/window/native-buttons";
import { useSystemWindowTheme } from "@/features/window/theme";
import { onTitleBarContextMenu, WindowControls } from "@/features/window/window-controls";
import { useShowWindow } from "@/hooks/use-show-window";
import type { VisualisedWindow } from "@/ipc";
import { useKept } from "@/stores/app-value";
import { logFailure } from "@/utils/log";
import { Details } from "./details";
import { type Problem, findProblems } from "./problems";
import { above, counted, nodesOf, search, tabKey } from "./tree";
import { TreeView } from "./tree-view";
import { windows as liveWindows } from "./windows";

// Where the Mac's own buttons sit: in the middle of the title bar's 52px.
const BUTTONS_INSET = 19;

export function Visualiser() {
  const theme = useSystemWindowTheme();
  const live = useKept(liveWindows);
  // The windows as they were when paused.
  const [paused, setPaused] = useState<readonly VisualisedWindow[] | null>(null);
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState<string | null>(null);
  const [folded, setFolded] = useState<ReadonlySet<string>>(new Set());
  useShowWindow(theme.ready && live !== null);
  useEffect(() => placeNativeButtons(() => [BUTTONS_INSET, BUTTONS_INSET], []), []);

  const windows = paused ?? live ?? [];
  const found = search(windows, query);
  const problems = findProblems(windows);
  const fold = (key: string, away: boolean) => {
    const next = new Set(folded);
    if (away) next.add(key);
    else next.delete(key);
    setFolded(next);
  };
  // Selects a node named outside the tree, and shows its row there.
  const reveal = (key: string) => {
    const open = new Set(above(windows, key));
    setQuery("");
    setFolded(new Set([...folded].filter((each) => !open.has(each))));
    setSelected(key);
  };

  return (
    <TooltipProvider>
      <div className="flex h-full flex-col">
        <header
          onContextMenu={onTitleBarContextMenu}
          className="drag flex h-13 shrink-0 items-center gap-2 pl-[calc(var(--window-buttons)+1rem)]"
        >
          <h1 className="font-semibold whitespace-nowrap">Browser Visualiser</h1>
          <Totals windows={windows} />
          <SearchField label="Filter" value={query} onChange={setQuery} className="ml-auto h-7 w-50" />
          <Button
            icon={paused ? Play : Pause}
            label={paused ? "Resume" : "Pause"}
            pressed={paused !== null}
            onClick={() => setPaused(paused ? null : windows)}
            className="no-drag"
          />
          <CopyButton windows={windows} />
          <span className="w-1 shrink-0" />
          <WindowControls className="h-full" />
        </header>
        <Problems problems={problems} onSelect={reveal} />
        <div className="flex min-h-0 flex-1">
          <ScrollArea className="min-w-0 flex-1" viewportClassName="size-full">
            <TreeView
              windows={found}
              selected={selected}
              // A search shows all it finds.
              folded={query.trim() ? new Set() : folded}
              wrong={new Set(problems.map(({ node }) => node))}
              onSelect={setSelected}
              onFold={fold}
            />
            {found.length === 0 && (
              <p className="p-8 text-center text-fg-3">{query ? "Nothing found" : "No windows"}</p>
            )}
          </ScrollArea>
          <aside aria-label="Details" className="flex w-85 shrink-0 flex-col border-l border-separator">
            <Details
              node={selected ? nodesOf(windows).get(selected) : undefined}
              problems={problems.filter(({ node }) => node === selected)}
              onSelectTab={(id) => reveal(tabKey({ id }))}
            />
          </aside>
        </div>
      </div>
    </TooltipProvider>
  );
}

function Totals({ windows }: { windows: readonly VisualisedWindow[] }) {
  const shown = windows.filter(({ kind }) => kind !== "missing");
  const browsers = windows.flatMap((window) => window.browsers);
  const tabs = browsers.flatMap((browser) => browser.tabs);
  return (
    <span className="truncate text-subtitle text-fg-3 tabular-nums">
      {[counted(shown.length, "window"), counted(browsers.length, "Browser"), counted(tabs.length, "tab")].join(" · ")}
    </span>
  );
}

// Copies all of it, to paste into a bug report. Its addresses go with it.
function CopyButton({ windows }: { windows: readonly VisualisedWindow[] }) {
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(() => setCopied(false), 1500);
    return () => clearTimeout(timer);
  }, [copied]);
  const copy = () =>
    navigator.clipboard.writeText(JSON.stringify(windows, null, 2)).then(() => setCopied(true), logFailure);
  return <Button icon={copied ? Check : Copy} label="Copy as JSON" onClick={() => void copy()} className="no-drag" />;
}

function Problems({ problems, onSelect }: { problems: Problem[]; onSelect: (key: string) => void }) {
  if (problems.length === 0) return null;
  return (
    <section aria-label="Problems" className="mx-3 mb-3 shrink-0 rounded-row bg-fill p-1">
      <ScrollArea viewportClassName="max-h-28">
        {problems.map(({ node, text }) => (
          <Button key={`${node} ${text}`} shape="row" className="h-7 gap-2" onClick={() => onSelect(node)}>
            <Glyph icon={TriangleAlert} size={13} className="shrink-0 text-danger" />
            <span className="truncate">{text}</span>
          </Button>
        ))}
      </ScrollArea>
    </section>
  );
}
