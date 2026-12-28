// What wren://design shows of the theme that every control is drawn with: its
// colours, type, corners, shadows, surfaces and motion (theme-names.ts). They
// are drawn on the window, so they take its scheme and its space's colour as
// the page's theme changes.

import { type ReactNode, useState } from "react";
import { Button } from "@/components/ui/button/button";
import { cn } from "@/utils/cn";
import { Computed, Named, Spec } from "./spec";
import {
  type Colour,
  COLOURS,
  CORNERS,
  CURVES,
  DURATIONS,
  nameOf,
  namesOf,
  PALETTE,
  SHADOWS,
  SURFACES,
  TYPE
} from "./theme-names";

const SWATCHES = "grid grid-cols-[repeat(auto-fill,minmax(5rem,1fr))] items-start gap-4";

export function Colours() {
  return (
    <>
      <Spec
        name="Space"
        use="The colour the space’s theme gives, which the rest take theirs from."
        className={SWATCHES}
      >
        <Named name="space-shown">
          <span className="h-14 rounded-field bg-(--space-shown) inset-ring inset-ring-separator" />
        </Named>
      </Spec>
      {COLOURS.map(({ name, use, colours }) => (
        <Spec key={name} name={name} use={use} className={SWATCHES}>
          <Swatches colours={colours} />
        </Spec>
      ))}
      <Spec name="Palette" use="For the omnibox, the find bar and the tab switcher, on their own surface.">
        <div data-scheme="system" className={cn("palette surface surface-large w-full p-5", SWATCHES)}>
          <Swatches colours={PALETTE} />
        </div>
      </Spec>
    </>
  );
}

// A text's colour is shown as text, and a fill's as a fill, with the colour of
// what is written on it if it has one.
function Swatches({ colours }: { colours: Colour[] }) {
  return colours.map((colour) => (
    <Named
      key={namesOf(colour).join()}
      name={namesOf(colour)
        // The palette's are together, on their own.
        .map((name) => name.replace(/^palette-/, ""))
        .join(" + ")}
    >
      <span
        className={cn(
          "grid h-14 place-items-center rounded-field text-page-heading font-semibold",
          colour.fill ?? "inset-ring inset-ring-separator",
          colour.text
        )}
      >
        {colour.text && "Aa"}
      </span>
    </Named>
  ));
}

const fontSize = (style: CSSStyleDeclaration) => style.fontSize;

export function Type() {
  return TYPE.map(({ className, use }) => (
    <Spec
      key={className}
      name={nameOf(className)}
      use={
        <>
          {use} · <Computed className={className} read={fontSize} />
        </>
      }
    >
      <span className={cn("min-w-0 truncate py-1", className, className === "text-page-title" && "font-semibold")}>
        Spaces keep separate sets of tabs
      </span>
    </Spec>
  ));
}

const corner = (style: CSSStyleDeclaration) => style.borderTopLeftRadius;

export function Shape() {
  return (
    <>
      <Spec name="Corners" use="Named for what they are on, so that one nests in another." className={SWATCHES}>
        {CORNERS.map((className) => (
          <Named key={className} name={nameOf(className)} detail={<Computed className={className} read={corner} />}>
            <span className={cn("size-16 bg-fill inset-ring inset-ring-separator", className)} />
          </Named>
        ))}
      </Spec>
      <Spec name="Shadows" use="The edge that lifts a control, or sinks it." className={SWATCHES}>
        {SHADOWS.map((className) => (
          <Named key={className} name={nameOf(className)}>
            <span className={cn("size-16 rounded-field bg-raised", className)} />
          </Named>
        ))}
      </Spec>
      <Spec
        name="Surfaces"
        use="The one material of all that shows over the window. Light or dark as the system is."
        className="grid grid-cols-[repeat(auto-fill,minmax(9rem,1fr))] gap-5"
      >
        {["", ...SURFACES].map((className) => (
          <div
            key={className}
            data-scheme="system"
            className={cn("surface grid h-20 place-items-center text-subtitle", className)}
          >
            {className || "surface"}
          </div>
        ))}
      </Spec>
      <Spec
        name="Liquid Glass"
        use="A stand-in blur here, as in any tab. The window draws the real glass."
        className="grid grid-cols-[repeat(auto-fill,minmax(9rem,1fr))] gap-5"
      >
        <span className="grid h-12 place-items-center rounded-full text-subtitle glass">glass</span>
        <span className="grid h-12 place-items-center rounded-full text-subtitle glass-clear">glass-clear</span>
      </Spec>
    </>
  );
}

const milliseconds = (style: CSSStyleDeclaration) => `${parseFloat(style.transitionDuration) * 1000}ms`;

export function Motion() {
  const [far, setFar] = useState(false);
  return (
    <>
      <Button variant="filled" className="mb-5" onClick={() => setFar(!far)}>
        Play
      </Button>
      <Spec name="Durations" use="How long a transition takes. All four start together.">
        <div className="flex w-full flex-col gap-4">
          {DURATIONS.map(({ className, use }) => (
            <Runner
              key={className}
              far={far}
              className={cn("ease-out-strong", className)}
              name={nameOf(className)}
              detail={
                <>
                  {use} · <Computed className={className} read={milliseconds} />
                </>
              }
            />
          ))}
        </div>
      </Spec>
      <Spec name="Curves" use="How it speeds up and slows down, each at the slow duration.">
        <div className="flex w-full flex-col gap-4">
          {CURVES.map(({ className, use }) => (
            <Runner
              key={className}
              far={far}
              className={cn("duration-slow", className)}
              name={className}
              detail={use}
            />
          ))}
        </div>
      </Spec>
    </>
  );
}

// A dot that runs along a track, there and back.
function Runner({
  far,
  className,
  name,
  detail
}: {
  far: boolean;
  className: string;
  name: string;
  detail: ReactNode;
}) {
  return (
    <Named name={name} detail={detail}>
      <span className="block rounded-full bg-fill p-0.5">
        {/* As wide as its run, so that it moves by its own width. */}
        <span className={cn("block w-[calc(100%-1rem)] transition-transform", far && "translate-x-full", className)}>
          <span className="block size-4 rounded-full bg-accent" />
        </span>
      </span>
    </Named>
  );
}
