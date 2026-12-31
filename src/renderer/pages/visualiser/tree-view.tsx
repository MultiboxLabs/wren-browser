// The tree: a window's row, its Browsers' under it, and their tabs' under
// those. A press selects a row, and its chevron or the left and right arrows
// fold it. The up and down arrows go from row to row, and left from a row with
// nothing to fold goes to the one it is under.

import { AppWindow, ChevronRight, Globe, Layers, type LucideIcon, TriangleAlert } from "lucide-react";
import { type KeyboardEvent, type ReactNode, useEffect, useRef } from "react";
import { Button } from "@/components/ui/button/button";
import { Glyph } from "@/components/ui/glyph";
import type { VisualisedBrowser, VisualisedTab, VisualisedWindow } from "@/ipc";
import { cn } from "@/utils/cn";
import { browserKey, browserName, counted, tabKey, tabName, windowKey, windowName } from "./tree";

type Tree = {
  selected: string | null;
  folded: ReadonlySet<string>;
  /** The keys of the nodes with something wrong. */
  wrong: ReadonlySet<string>;
  onSelect: (key: string) => void;
  onFold: (key: string, folded: boolean) => void;
};

export function TreeView({ windows, ...tree }: Tree & { windows: readonly VisualisedWindow[] }) {
  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    const rows = [...event.currentTarget.querySelectorAll<HTMLElement>("[data-node]")];
    const at = rows.indexOf(document.activeElement as HTMLElement);
    if (at < 0) return;
    const row = rows[at];
    const key = row.dataset.node!;
    // Null on a row with nothing to fold.
    const unfolded = row.ariaExpanded;
    const go = (to: HTMLElement | undefined) => {
      if (!to) return;
      to.focus();
      tree.onSelect(to.dataset.node!);
    };
    if (event.key === "ArrowDown") go(rows[at + 1]);
    else if (event.key === "ArrowUp") go(rows[at - 1]);
    else if (event.key === "ArrowRight" && unfolded === "false") tree.onFold(key, false);
    else if (event.key === "ArrowLeft" && unfolded === "true") tree.onFold(key, true);
    else if (event.key === "ArrowLeft")
      go(rows.slice(0, at).findLast((above) => Number(above.ariaLevel) < Number(row.ariaLevel)));
    else return;
    event.preventDefault();
  };
  return (
    <div role="tree" aria-label="Windows" onKeyDown={onKeyDown} className="flex flex-col gap-3 p-3 pt-0">
      {windows.map((window) => (
        <WindowRows key={windowKey(window)} window={window} tree={tree} />
      ))}
    </div>
  );
}

function WindowRows({ window, tree }: { window: VisualisedWindow; tree: Tree }) {
  const { active, closing, kind, browsers } = window;
  return (
    <Branch
      id={windowKey(window)}
      level={1}
      icon={AppWindow}
      name={windowName(window)}
      detail={counted(browsers.length, "Browser")}
      tree={tree}
      tags={
        <>
          {active && <Tag tone="good">Key</Tag>}
          {closing && <Tag tone="bad">Closing</Tag>}
        </>
      }
    >
      {browsers.length > 0 ? (
        browsers.map((browser) => (
          <BrowserRows key={browserKey(browser)} browser={browser} tree={tree} several={kind === "tabbed"} />
        ))
      ) : (
        <p className="py-1 pl-7 text-subtitle text-fg-3">No Browser</p>
      )}
    </Branch>
  );
}

/** `several`: its window can have others, so it says when it is the one in front. */
function BrowserRows({ browser, tree, several }: { browser: VisualisedBrowser; tree: Tree; several: boolean }) {
  const { id, front, offTheRecord, tabs } = browser;
  return (
    <Branch
      id={browserKey(browser)}
      level={2}
      icon={Layers}
      name={browserName(browser)}
      detail={`#${id} · ${counted(tabs.length, "tab")}`}
      tree={tree}
      tags={
        <>
          {several && front && <Tag tone="good">Front</Tag>}
          {offTheRecord && <Tag>Off the record</Tag>}
        </>
      }
    >
      {tabs.map((tab) => (
        <TabRow key={tabKey(tab)} tab={tab} tree={tree} />
      ))}
    </Branch>
  );
}

function TabRow({ tab, tree }: { tab: VisualisedTab; tree: Tree }) {
  const { active, role, unloaded, discarded, crashed, loading, audible, group, split } = tab;
  return (
    <Row
      id={tabKey(tab)}
      level={3}
      icon={Globe}
      name={tabName(tab)}
      detail={tab.title ? tab.url : ""}
      // One with no page in memory is fainter.
      faint={unloaded}
      tree={tree}
      tags={
        <>
          {role !== "listed" && <Tag tone={role}>{ROLE_NAMES[role]}</Tag>}
          {active && <Tag tone="good">Active</Tag>}
          {crashed && <Tag tone="bad">Crashed</Tag>}
          {loading && <Tag>Loading</Tag>}
          {unloaded && <Tag>{discarded ? "Unloaded" : "Not loaded"}</Tag>}
          {audible && <Tag>Sound</Tag>}
          {group && <Tag>Group</Tag>}
          {split && <Tag>Split</Tag>}
        </>
      }
    />
  );
}

const ROLE_NAMES: Record<Exclude<VisualisedTab["role"], "listed">, string> = {
  placeholder: "Placeholder",
  pin: "Pin",
  peek: "Peek",
  leaving: "Leaving"
};

type RowProps = {
  id: string;
  level: number;
  icon: LucideIcon;
  name: string;
  detail: string;
  tags: ReactNode;
  tree: Tree;
};

// A row and what is under it, which folds away.
function Branch({ children, ...row }: RowProps & { children: ReactNode }) {
  const folded = row.tree.folded.has(row.id);
  return (
    <div>
      <Row {...row} folded={folded} />
      {!folded && (
        <div role="group" className="ml-4.5 border-l border-separator pl-2">
          {children}
        </div>
      )}
    </div>
  );
}

function Row({
  id,
  level,
  icon,
  name,
  detail,
  tags,
  tree,
  faint = false,
  folded
}: RowProps & {
  faint?: boolean;
  /** Without it, it has nothing under it to fold. */
  folded?: boolean;
}) {
  const selected = tree.selected === id;
  const row = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (selected) row.current?.scrollIntoView({ block: "nearest" });
  }, [selected]);
  return (
    <div ref={row} className="flex items-center">
      {folded === undefined ? (
        <span className="w-1.5 shrink-0" />
      ) : (
        <Button
          shape="small"
          variant="bare"
          tabIndex={-1}
          label={folded ? "Unfold" : "Fold"}
          tooltip={false}
          onClick={() => tree.onFold(id, !folded)}
        >
          <Glyph
            icon={ChevronRight}
            size={12}
            className={cn("transition-transform duration-quick", !folded && "rotate-90")}
          />
        </Button>
      )}
      <Button
        shape="row"
        role="treeitem"
        data-node={id}
        aria-level={level}
        aria-expanded={folded === undefined ? undefined : !folded}
        aria-selected={selected}
        pressed={selected}
        onClick={() => tree.onSelect(id)}
        onDoubleClick={() => folded !== undefined && tree.onFold(id, !folded)}
        className="h-7 min-w-0 flex-1 gap-2"
      >
        <Glyph icon={icon} size={14} className={cn("shrink-0 text-fg-2", faint && "opacity-50")} />
        <span className={cn("max-w-[60%] shrink-0 truncate", level < 3 && "font-medium", faint && "text-fg-3")}>
          {name}
        </span>
        <span className="min-w-0 flex-1 truncate text-subtitle text-fg-3 tabular-nums">{detail}</span>
        {tree.wrong.has(id) && (
          <Glyph icon={TriangleAlert} size={13} className="shrink-0 text-danger" aria-label="Has a problem" />
        )}
        <span className="flex shrink-0 gap-1">{tags}</span>
      </Button>
    </div>
  );
}

// Each role has a colour of its own, to be told apart down a long list.
const TONES = {
  plain: "bg-fill text-fg-2",
  good: "bg-[oklch(0.65_0.15_150/0.2)] text-fg",
  bad: "bg-[oklch(0.6_0.2_27/0.22)] text-fg",
  placeholder: "bg-[oklch(0.65_0.02_260/0.3)] text-fg",
  pin: "bg-[oklch(0.65_0.15_250/0.22)] text-fg",
  peek: "bg-[oklch(0.65_0.15_310/0.22)] text-fg",
  leaving: "bg-[oklch(0.7_0.15_70/0.25)] text-fg"
};

function Tag({ tone = "plain", children }: { tone?: keyof typeof TONES; children: ReactNode }) {
  return <span className={cn("rounded-favicon px-1.5 py-0.5 text-caption leading-none", TONES[tone])}>{children}</span>;
}
