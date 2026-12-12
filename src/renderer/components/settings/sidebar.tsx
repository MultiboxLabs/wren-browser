// A settings window's sidebar (frame.tsx): a search field over its panes,
// which are in sections, each with its tile icon and name. The one chosen
// has a neutral fill, paler while the window is out of use (settings.css).
// Up and Down choose the one above or below, as in the platform's sidebars.

import { ArrowUpRight, Search } from "lucide-react";
import { type KeyboardEvent, type ReactNode, useLayoutEffect, useRef } from "react";
import { Glyph } from "@/components/ui/glyph";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";

/** The panes, in their sections. */
export function Sidebar({ children }: { children: ReactNode }) {
  const list = useRef<HTMLDivElement>(null);
  // A shorter window or a cleared search can put the selection below the fold.
  useLayoutEffect(() => {
    const reveal = () => list.current?.querySelector('[aria-current="page"]')?.scrollIntoView({ block: "nearest" });
    reveal();
    window.addEventListener("resize", reveal);
    return () => window.removeEventListener("resize", reveal);
  }, [children]);

  // Up and Down move to the next pane and choose it.
  const move = (event: KeyboardEvent<HTMLDivElement>) => {
    const step = event.key === "ArrowDown" ? 1 : event.key === "ArrowUp" ? -1 : 0;
    if (!step) return;
    const items = [...event.currentTarget.querySelectorAll<HTMLButtonElement>("[data-settings-item]")];
    const at = items.findIndex((item) => item === event.target);
    const next = items[at + step];
    if (!next) return;
    event.preventDefault();
    next.focus();
    next.click();
  };
  return (
    <div ref={list} onKeyDown={move} className="flex flex-col gap-(--settings-section-gap)">
      {children}
    </div>
  );
}

/** Panes that go together, under a heading if they have one. */
export function SidebarSection({ label, children }: { label?: string; children: ReactNode }) {
  return (
    <div role="group" aria-label={label} className="flex flex-col gap-(--settings-item-gap)">
      {label && (
        <h2 className="settings-caption px-(--settings-item-padding) pb-(--settings-item-gap) font-semibold">
          {label}
        </h2>
      )}
      {children}
    </div>
  );
}

/** A pane: its tile icon (one of components/tile-icon.tsx), then its name. */
export function SidebarItem({
  icon,
  label,
  selected,
  tabStop,
  onSelect
}: {
  icon: ReactNode;
  label: string;
  selected: boolean;
  tabStop: boolean;
  onSelect: () => void;
}) {
  return (
    <button
      type="button"
      data-settings-item
      aria-current={selected ? "page" : undefined}
      tabIndex={tabStop ? 0 : -1}
      onClick={onSelect}
      className={cn(
        "flex h-(--settings-item-height) w-full shrink-0 items-center gap-(--settings-control-gap) rounded-(--settings-item-radius) px-(--settings-item-padding) text-left",
        selected ? "bg-(--settings-selection)" : "hover:bg-(--settings-fill) active:bg-(--settings-selection)"
      )}
    >
      <span className="grid size-(--settings-item-tile) shrink-0 *:size-full">{icon}</span>
      <span className="truncate">{label}</span>
    </button>
  );
}

/**
 * The search field atop the sidebar, a capsule with a magnifying glass.
 * Escape clears it; Return chooses the first pane it found (`onSubmit`).
 */
export function SidebarSearch({
  value,
  onChange,
  onSubmit
}: {
  value: string;
  onChange: (value: string) => void;
  onSubmit: () => void;
}) {
  return (
    <label className="settings-search settings-sidebar-control no-drag gap-1.5 bg-(--settings-search) px-(--settings-control-padding) text-(--settings-label-2) inset-ring inset-ring-(--settings-edge)">
      <Glyph icon={Search} size={14} className="shrink-0" />
      <input
        type="search"
        value={value}
        onChange={(event) => onChange(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Escape" && value) {
            event.preventDefault();
            onChange("");
          }
          if (event.key === "Enter") onSubmit();
        }}
        placeholder={strings.settings.window.search}
        aria-label={strings.settings.window.search}
        spellCheck={false}
        // Without the search field's own look, whose padding sets its text
        // off the middle of the capsule.
        className="min-w-0 flex-1 appearance-none self-stretch bg-transparent p-0 text-(--settings-label) outline-none placeholder:text-(--settings-label-2) [&::-webkit-search-decoration]:hidden"
      />
    </label>
  );
}

/** What the sidebar says when a search finds no pane. */
export function SidebarEmpty() {
  return (
    <p className="p-(--settings-item-padding) text-center text-(--settings-label-2)">
      {strings.settings.window.noResults}
    </p>
  );
}

/** Opens the rest of the settings in a tab. It stays below the scrolling panes. */
export function MoreSettings({ onOpen, matched }: { onOpen: () => void; matched: boolean }) {
  return (
    <div className="shrink-0 px-(--settings-sidebar-padding) pt-(--settings-control-gap) pb-(--settings-sidebar-padding)">
      <button
        type="button"
        onClick={onOpen}
        aria-description={strings.settings.moreSettings.about}
        className={cn(
          "settings-sidebar-control settings-group relative w-full justify-center gap-1 active:brightness-90",
          "before:absolute before:inset-0 before:rounded-[inherit]",
          matched ? "before:bg-(--settings-selection)" : "hover:before:bg-(--settings-fill)"
        )}
      >
        {strings.settings.moreSettings.name}
        <Glyph icon={ArrowUpRight} size={13} aria-hidden />
      </button>
    </div>
  );
}
