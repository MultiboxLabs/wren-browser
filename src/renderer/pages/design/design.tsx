// wren://design, in a tab: all that Wren is drawn with, laid out on the window
// as a space's theme draws it, for working on how it looks. `PARTS` lists what
// it shows, and design.test.ts fails when a shared control or a name of the
// theme is not there. The theme is picked here, with the picker the Library's
// spaces use (features/space/space-fields.tsx), and nothing the page picks
// reaches a space.

import { type ComponentType, useEffect, useMemo, useState } from "react";
import { ThemePopover } from "@/features/space/space-fields";
import { ThemeLayers, ThemeSwatch } from "@/features/theme-picker/theme-swatch";
import { Button } from "@/components/ui/button/button";
import { TooltipProvider } from "@/components/ui/tooltip/tooltip";
import type { SpaceTheme } from "@/ipc";
import { draftSpace, personal } from "@/stores/space-look";
import { useWindowTheme } from "@/features/window/theme";
import { useWindowAspect } from "@/hooks/use-aspect";
import { Buttons } from "./buttons";
import { Choices, Fields, Lists, Marks } from "./controls";
import { Colours, Motion, Shape, Type } from "./foundations";
import { Icons } from "./icons";
import { Overlays } from "./overlays";
import { Section } from "./spec";

// Where the theme picked last is kept, so a reload keeps it. The page's
// own, in the tab's profile: a convenience, so the page works without it.
const KEPT = "design.theme";

function keptTheme(): SpaceTheme {
  try {
    const kept = localStorage.getItem(KEPT);
    if (kept) return JSON.parse(kept) as SpaceTheme;
  } catch {
    // Storage that is blocked or holds something else starts afresh.
  }
  return personal.theme;
}

function keep(theme: SpaceTheme) {
  try {
    localStorage.setItem(KEPT, JSON.stringify(theme));
  } catch {
    // Not kept: the page still draws it.
  }
}

type Part = { id: string; title: string; about: string; Content: ComponentType };

const PARTS: { title: string; parts: Part[] }[] = [
  {
    title: "Foundations",
    parts: [
      {
        id: "colour",
        title: "Colour",
        about: "Most of it comes from the space’s theme. Pick another to see it change.",
        Content: Colours
      },
      { id: "type", title: "Type", about: "The system’s font, in sizes named for what they are on.", Content: Type },
      { id: "icons", title: "Icons", about: "Drawn in the text’s colour, but for the tiles.", Content: Icons },
      { id: "shape", title: "Shape", about: "Corners, shadows, and the material they are on.", Content: Shape },
      { id: "motion", title: "Motion", about: "Short, and quickest at the start.", Content: Motion }
    ]
  },
  {
    title: "Controls",
    parts: [
      { id: "buttons", title: "Buttons", about: "Each variant on what it is made to stand on.", Content: Buttons },
      { id: "choices", title: "Choices", about: "On or off, one of a few, or how much.", Content: Choices },
      {
        id: "fields",
        title: "Fields",
        about: "Sunk into what they are on, where a button stands out.",
        Content: Fields
      },
      { id: "lists", title: "Lists", about: "Rows, and the panels that hold them.", Content: Lists },
      { id: "marks", title: "Marks", about: "Small things that say something about what they are on.", Content: Marks },
      {
        id: "overlays",
        title: "Over the Window",
        about: "Light or dark as the system is, not as the space’s theme is.",
        Content: Overlays
      }
    ]
  }
];

const ALL_PARTS = PARTS.flatMap(({ parts }) => parts);

export function Design() {
  const [theme, setTheme] = useState(keptTheme);
  // As a space being made, its colours are drawn at once as they are picked.
  const space = useMemo(() => draftSpace(theme), [theme]);
  useWindowTheme(space);
  const pick = (next: SpaceTheme) => {
    setTheme(next);
    keep(next);
  };
  return (
    <TooltipProvider>
      <Window theme={theme} />
      <div className="relative mx-auto flex max-w-270 flex-col gap-x-14 px-8 md:flex-row">
        <Sidebar theme={theme} onPick={pick} />
        <main className="flex min-w-0 flex-1 flex-col gap-20 pt-10 pb-[40vh]">
          <header>
            <h1 className="text-page-title font-semibold tracking-[-0.02em]">Design</h1>
            <p className="mt-1 text-page-body text-fg-2">What Wren is drawn with, on a space’s theme.</p>
          </header>
          {ALL_PARTS.map(({ Content, ...part }) => (
            <Section key={part.id} {...part}>
              <Content />
            </Section>
          ))}
        </main>
      </div>
    </TooltipProvider>
  );
}

// The theme, which stays in reach as the page scrolls under it, and the parts.
function Sidebar({ theme, onPick }: { theme: SpaceTheme; onPick: (theme: SpaceTheme) => void }) {
  const current = useCurrentPart();
  return (
    <nav
      aria-label="Design"
      // Its sides reach past what it holds, so that they do not cut the theme's shadow.
      className="-mx-3 flex shrink-0 flex-col gap-6 px-3 pt-10 md:sticky md:top-0 md:h-screen md:w-50 md:overflow-y-auto md:pb-10"
    >
      <ThemePopover
        theme={theme}
        onChange={onPick}
        trigger={
          <Button shape="none" className="h-11 w-full rounded-field">
            <ThemeSwatch theme={theme} lifted className="h-11 w-full rounded-field" contentClassName="font-medium">
              Theme
            </ThemeSwatch>
          </Button>
        }
      />
      {PARTS.map(({ title, parts }) => (
        <div key={title} className="flex flex-wrap gap-0.5 md:flex-col">
          <span className="w-full px-2.5 pb-1 text-subtitle font-semibold text-fg-3">{title}</span>
          {parts.map((part) => (
            <Button
              key={part.id}
              shape="row"
              pressed={part.id === current}
              aria-current={part.id === current ? "location" : undefined}
              onClick={() => document.getElementById(part.id)?.scrollIntoView()}
              className="h-8 w-auto px-2.5 md:w-full"
            >
              {part.title}
            </Button>
          ))}
        </div>
      ))}
    </nav>
  );
}

// The part being read: the last whose top has passed the window's upper third,
// or the first.
function useCurrentPart() {
  const [current, setCurrent] = useState(ALL_PARTS[0].id);
  useEffect(() => {
    const read = () => {
      const passed = ALL_PARTS.filter(
        ({ id }) => document.getElementById(id)!.getBoundingClientRect().top < innerHeight / 3
      );
      setCurrent((passed.at(-1) ?? ALL_PARTS[0]).id);
    };
    read();
    addEventListener("scroll", read, { passive: true });
    addEventListener("resize", read);
    return () => {
      removeEventListener("scroll", read);
      removeEventListener("resize", read);
    };
  }, []);
  return current;
}

// The window under the page, as the space's window draws it over its blur:
// a tab has no blur, so a stand-in for it is under the theme.
function Window({ theme }: { theme: SpaceTheme }) {
  const aspect = useWindowAspect();
  return (
    <div aria-hidden className="pointer-events-none fixed inset-0">
      <ThemeLayers theme={theme} layout={{ aspect, material: 1 }} />
    </div>
  );
}
