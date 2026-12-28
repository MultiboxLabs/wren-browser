// How wren://design lays out what it shows: a section for each kind of thing,
// and in it a line for each thing, its name and what it is for at the left and
// the thing itself at the right.

import { type ReactNode, useLayoutEffect, useRef, useState } from "react";
import { cn } from "@/utils/cn";

export function Section({
  id,
  title,
  about,
  children
}: {
  id: string;
  title: string;
  about: string;
  children: ReactNode;
}) {
  return (
    <section id={id} aria-labelledby={`${id}-title`} className="scroll-mt-10">
      <h2 id={`${id}-title`} className="text-page-heading font-semibold tracking-[-0.01em]">
        {title}
      </h2>
      <p className="mt-1 mb-5 text-pretty text-fg-2">{about}</p>
      {children}
    </section>
  );
}

/** `name` is as the code has it. */
export function Spec({
  name,
  use,
  className,
  children
}: {
  name: string;
  use?: ReactNode;
  /** What is shown's own classes: how it lies side by side. */
  className?: string;
  children: ReactNode;
}) {
  return (
    <div className="grid gap-x-8 gap-y-3 border-t border-separator py-5 lg:grid-cols-[11rem_minmax(0,1fr)]">
      <div className="flex flex-col gap-1">
        <h3 className="font-medium">{name}</h3>
        {use && <p className="text-subtitle leading-normal text-pretty text-fg-3">{use}</p>}
      </div>
      <div className={cn("flex min-w-0 flex-wrap items-center gap-x-6 gap-y-4", className)}>{children}</div>
    </div>
  );
}

/** One of several alike, with its name under it, and a line under that. */
export function Named({ name, detail, children }: { name: string; detail?: ReactNode; children: ReactNode }) {
  return (
    <figure className="flex min-w-0 flex-col gap-2">
      {children}
      <figcaption className="flex min-w-0 flex-col gap-0.5 text-caption text-fg-2">
        <span className="wrap-break-word">{name}</span>
        {detail && <span className="text-fg-3 tabular-nums">{detail}</span>}
      </figcaption>
    </figure>
  );
}

/** What the theme makes of a CSS property under `className`, such as the size of `text-ui`. */
export function Computed({ className, read }: { className: string; read: (style: CSSStyleDeclaration) => string }) {
  const probe = useRef<HTMLSpanElement>(null);
  const [value, setValue] = useState("");
  useLayoutEffect(() => setValue(read(getComputedStyle(probe.current!))), [className, read]);
  return (
    <>
      <span ref={probe} aria-hidden className={cn("hidden", className)} />
      {value}
    </>
  );
}
